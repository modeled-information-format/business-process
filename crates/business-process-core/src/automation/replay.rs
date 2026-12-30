//! What an automation did, held against its approved records.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::controls::{departure, open_step, title, usable_log, without_end};
use super::sheet::{Sheet, SheetError, is_operation};
use crate::log::record::{plain, uuid, yaml};
use crate::log::{count, hex};
use crate::outcomes::same;

/// The events that end a case.
const ENDS: [&str; 3] = ["finished", "handed-over", "denied"];

/// What a log of an automation shows.
#[derive(Debug)]
pub struct Replay<'a> {
    sheet: &'a Sheet<'a>,
    log: &'a [Value],
    is_one_case: bool,
    cases: Vec<&'a str>,
    /// The number of cases, by how they ended.
    ends: BTreeMap<&'static str, usize>,
    /// The cases that began with other records than those of now.
    others: usize,
    /// The cases with each departure: its reason and the operation.
    departures: BTreeMap<(&'static str, String), usize>,
}

/// Holds each action that the log shows as done to the same rules as `check_action`, at the point
/// where it was done. Only for the case `only`, if there is one.
///
/// # Errors
///
/// Fails if an event cannot be read, if no case is left, or if the automation is not approved for the
/// version of the process now, because nobody can tell then what was approved.
pub fn replay<'a>(
    sheet: &'a Sheet<'a>,
    log: &'a [Value],
    only: Option<&str>,
) -> Result<Replay<'a>, SheetError> {
    usable_log(log)?;
    let unusable = |place: &str, reason: String| SheetError::Unusable {
        place: place.to_owned(),
        reason,
    };
    if let Some(reason) = sheet.not_ready() {
        return Err(unusable("the automation", reason));
    }
    if sheet.current_version().is_none() {
        let reason = "is not approved for the version of the process now".to_owned();
        return Err(unusable("the automation", reason));
    }
    let cases: BTreeSet<&str> = log.iter().filter_map(|one| one["case"].as_str()).collect();
    let cases = cases.into_iter();
    let cases: Vec<&str> = cases
        .filter(|case| only.is_none_or(|only| only == *case))
        .collect();
    if cases.is_empty() {
        return Err(unusable("the log", "has no such case".to_owned()));
    }
    let made_from = sheet.made_from();
    let mut found = Replay {
        sheet,
        log,
        is_one_case: only.is_some(),
        cases: cases.clone(),
        ends: BTreeMap::new(),
        others: 0,
        departures: BTreeMap::new(),
    };
    for case in cases {
        found.add(case, &made_from)?;
    }
    Ok(found)
}

impl Replay<'_> {
    fn add(&mut self, case: &str, made_from: &str) -> Result<(), SheetError> {
        let of_case = |one: &&Value| one["case"].as_str() == Some(case);
        let is = |one: &Value, name: &str| one["event"].as_str() == Some(name);
        let mut events = self.log.iter().filter(of_case);
        let start = events.find(|one| is(one, "started"));
        if start.is_some_and(|start| start["made_from"].as_str() != Some(made_from)) {
            self.others += 1;
            return Ok(());
        }
        let ends = |name: &&str| self.log.iter().filter(of_case).any(|one| is(one, name));
        let end = ENDS.into_iter().find(ends).unwrap_or("open");
        *self.ends.entry(end).or_default() += 1;
        let mut departures = BTreeSet::new();
        for (number, event) in self.log.iter().enumerate().filter(|(_, one)| of_case(one)) {
            let before = self.log.get(..number).unwrap_or_default();
            // A tool that failed or gave no answer was used too. What began was decided then, but
            // only for the inputs that it began with
            let began =
                without_end(before).filter(|(_, one)| of_case(one) && is_operation(one, event));
            let began = began.last();
            let is_end = ["done", "failed", "timed-out"]
                .iter()
                .any(|name| is(event, name));
            let why = match began {
                Some((_, one)) if is_end && same(&one["inputs"], &event["inputs"]) => None,
                Some((place, _)) if is_end => {
                    let before = self.log.get(..place).unwrap_or_default();
                    departure(self.sheet, made_from, before, event)?.or(Some("other-value"))
                },
                _ if is_end || is(event, "begun") => {
                    departure(self.sheet, made_from, before, event)?
                },
                _ => None,
            };
            departures.extend(why.map(|why| (why, title(event))));
        }
        if end == "finished" {
            let open = open_step(self.sheet, self.log, case);
            departures.extend(open.map(|step| ("unfinished", title(step))));
        }
        for departure in departures {
            *self.departures.entry(departure).or_default() += 1;
        }
        Ok(())
    }

    /// Whether everything was done as approved, as far as the log shows it.
    pub fn is_as_approved(&self) -> bool {
        self.departures.is_empty() && self.others == 0 && self.open() == 0
    }

    fn open(&self) -> usize {
        self.ends.get("open").copied().unwrap_or_default()
    }

    fn cases(&self) -> usize {
        self.ends.values().sum::<usize>() + self.others
    }

    /// The fields of the run that the replay gives.
    fn fields(&self) -> Map<String, Value> {
        let sheet = self.sheet.record;
        let departures = self.departures.iter().map(|((reason, operation), cases)| {
            json!({"reason": reason, "operation": operation, "case_count": cases})
        });
        let mut ends: Vec<String> = Vec::new();
        for (end, words) in [
            ("finished", "finished"),
            ("handed-over", "given to a person"),
            ("denied", "ended by a refused approval"),
            ("open", "not ended"),
        ] {
            ends.extend(self.ends.get(end).map(|count| format!("{count} {words}")));
        }
        if self.others > 0 {
            ends.push(format!("{} began with other records", self.others));
        }
        let scope = if self.is_one_case { "case" } else { "summary" };
        let version = &self
            .sheet
            .definition
            .map_or(&Value::Null, |one| one.entity())["definition_version"];
        let fields = json!({
            "run_scope": scope,
            "automation_id": sheet.name(),
            "definition_version": version,
            "case_count": self.cases(),
            "open_case_count": self.open(),
            "other_records_count": self.others,
            "run_outcome": ends.join(", "),
            "departures": departures.collect::<Value>(),
        });
        fields.as_object().cloned().unwrap_or_default()
    }

    /// What the log shows, as JSON.
    pub fn to_json(&self) -> Value {
        Value::Object(self.fields())
    }

    /// The same as a `process-run` record. It names no case, because a case may identify a person.
    ///
    /// # Errors
    ///
    /// Fails if the `entity_id` is empty or if one of the records has it already.
    pub fn to_record(&self, run: &crate::RunRecord, bytes: &[u8]) -> Result<String, SheetError> {
        let taken = self.sheet.records.by_id(&run.entity_id).is_some();
        if taken || run.entity_id.trim().is_empty() {
            return Err(SheetError::Unusable {
                place: "the entity_id of the new record".to_owned(),
                reason: "is empty, or another record has it".to_owned(),
            });
        }
        let (sheet, digest) = (self.sheet.record, hex(&Sha256::digest(bytes)));
        let created = run.created.to_string();
        let cases = count(self.cases(), "case");
        let name = format!("{cases} of the automation {}", sheet.text("name"));
        let mut entity = json!({
            "name": name,
            "entity_type": "process-run",
            "entity_id": run.entity_id,
            "log_ref": run.log_ref,
            "log_digest": format!("sha256:{digest}"),
        });
        let is_shown = |one: &&Value| {
            let case = one["case"].as_str();
            !self.is_one_case || case.is_some_and(|case| self.cases.contains(&case))
        };
        let times = self
            .log
            .iter()
            .filter(is_shown)
            .filter_map(|one| one["at"].as_str()?.parse().ok());
        let times: Vec<Timestamp> = times.collect();
        for (field, time) in [
            ("started", times.iter().min()),
            ("ended", times.iter().max()),
        ] {
            if let Some(time) = time {
                entity[field] = json!(time.to_string());
            }
        }
        if let Some(entity) = entity.as_object_mut() {
            entity.extend(self.fields());
        }
        let about = "Each action in the log of the automation, held against the approved records.";
        let of = self.sheet.definition.map_or(&sheet.urn, |one| &one.urn);
        let ontology = sheet.ontology();
        let front = json!({
            "id": uuid(&json!([digest, sheet.urn, run.entity_id])),
            "type": "episodic",
            "created": created,
            "modified": created,
            "title": name,
            "summary": about,
            "namespace": "_episodic/runs",
            "ontology": ontology,
            "entity": entity,
            "relationships": [{"type": "run-of", "target": of}],
            "temporal": {"validFrom": created, "recordedAt": created},
            "provenance": {
                "sourceType": "system_generated",
                "sourceRef": run.log_ref,
                "agent": concat!("business-process ", env!("CARGO_PKG_VERSION")),
            },
        });
        let mut record = "---".to_owned();
        yaml(&front, "\n", &mut record);
        record.extend(["\n---\n\n# ", &plain(&name), "\n\n", about, "\n"]);
        if !self.departures.is_empty() {
            record.push_str("\n## Not as approved\n\n| Operation | Why | Cases |\n|---|---|---|\n");
        }
        for ((reason, operation), cases) in &self.departures {
            record.extend([
                "| ",
                &plain(operation),
                " | ",
                reason,
                " | ",
                &cases.to_string(),
                " |\n",
            ]);
        }
        let process = self.sheet.definition.map_or(sheet, |one| one);
        let link = format!("- run-of [{}]({of})\n", plain(process.text("name")));
        record.extend(["\n## Relationships\n\n", &link]);
        Ok(record)
    }
}
