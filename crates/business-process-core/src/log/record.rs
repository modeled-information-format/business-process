//! A summary as a MIF record.

use std::fmt::Write as _;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::summary::Decided;
use super::{LogError, Summary, count, hex};

/// What a record of a run says that the log does not.
#[derive(Debug)]
pub struct RunRecord {
    /// The `entity_id` of the new record.
    pub entity_id: String,
    /// The address of the log. The log itself stays where it is.
    pub log_ref: String,
    /// When the record is made.
    pub created: Timestamp,
}

impl Summary {
    /// The summary as a `process-run` record. The same log, process and `entity_id` always give
    /// the same `id`.
    ///
    /// The record names no case, because a case may identify a person.
    ///
    /// # Errors
    ///
    /// Fails if the address or the `entity_id` is empty, or if one of the records has it already.
    pub fn to_record(&self, run: &RunRecord) -> Result<String, LogError> {
        let unusable = |reason| LogError::EntityId {
            id: run.entity_id.clone(),
            reason,
        };
        if run.log_ref.trim().is_empty() {
            return Err(LogError::NoAddress);
        }
        if run.entity_id.trim().is_empty() {
            return Err(unusable("it is empty"));
        }
        if self.used_ids.contains(&run.entity_id) {
            return Err(unusable("another record has it"));
        }
        let title = self.title();
        let created = run.created.to_string();
        let about = format!(
            "A summary of {} and {}, counted from the event log.",
            count(self.cases, "case"),
            count(self.names.iter().map(|a| a.1).sum(), "event")
        );
        let mut front = json!({
            "id": self.id(&run.entity_id),
            "type": "episodic",
            "created": created,
            "modified": created,
            "title": title,
            "summary": about,
            "namespace": "_episodic/runs",
            "ontology": self.process.ontology,
            "entity": self.entity(&title, run),
            "relationships": [{"type": "run-of", "target": self.process.urn}],
            "temporal": {"validFrom": created, "recordedAt": created},
            "provenance": {
                "sourceType": "system_generated",
                "sourceRef": run.log_ref,
                "agent": concat!("business-process ", env!("CARGO_PKG_VERSION")),
            },
        });
        if let Some(parts) = front.as_object_mut() {
            parts.retain(|_, value| !value.is_null());
        }
        let body = self.body(&title, &about);
        let mut record = "---".to_owned();
        yaml(&front, "\n", &mut record);
        record.extend(["\n---\n\n", &body]);
        Ok(record)
    }

    fn title(&self) -> String {
        let cases = count(self.cases, "case");
        let mut title = format!("{cases} of {}", self.process.name);
        if let (Some(from), Some(to)) = (self.started, self.ended) {
            let day = |time: Timestamp| time.to_string().chars().take(10).collect::<String>();
            title.extend([", ", &day(from), " to ", &day(to)]);
        }
        title
    }

    fn id(&self, entity_id: &str) -> String {
        uuid(&json!([self.digest, self.process.urn, entity_id]))
    }

    fn entity(&self, title: &str, run: &RunRecord) -> Value {
        let mut entity = Map::new();
        let mut add = |name: &str, value: Value| entity.insert(name.to_owned(), value);
        add("name", json!(title));
        add("entity_type", json!("process-run"));
        add("entity_id", json!(run.entity_id));
        add("run_scope", json!("summary"));
        add("case_count", json!(self.cases));
        for (name, time) in [("started", self.started), ("ended", self.ended)] {
            if let Some(time) = time {
                add(name, json!(time.to_string()));
            }
        }
        add("log_format", json!(self.format));
        add("log_ref", json!(run.log_ref));
        add("log_digest", json!(format!("sha256:{}", self.digest)));
        let mut settings = vec![self.settings.clone()];
        settings.extend(self.notes.iter().cloned());
        add("discovery_settings", json!(settings.join(". ")));
        if let Some(version) = &self.version {
            add("definition_version", json!(version));
        }
        let ran = |(id, count): &(String, usize)| json!({"activity_id": id, "count": count});
        let ran: Value = self.activities.iter().map(ran).collect();
        add("activity_counts", ran);
        if !self.decisions.is_empty() {
            let decisions = self.decisions.iter().map(decision_counts);
            add("decision_counts", decisions.collect::<Value>());
        }
        let skips = self.skips.iter().map(|skips| {
            let mut row = json!({"activity_id": skips.id});
            row.as_object_mut()
                .into_iter()
                .for_each(|row| row.extend(skips.counts()));
            row
        });
        add("skipped_counts", skips.collect::<Value>());
        add("unmatched_activities", json!(self.unmatched));
        Value::Object(entity)
    }

    fn body(&self, title: &str, about: &str) -> String {
        let mut body = format!("# {}\n\n{about}\n", plain(title));
        let mut table = |heading: &str, head: &str, rows: Vec<String>| {
            if !rows.is_empty() {
                let line = "|---".repeat(head.matches('|').count() - 1);
                // Writing to a text cannot fail
                let _ = write!(body, "\n## {heading}\n\n{head}\n{line}|\n{}", rows.concat());
            }
        };
        let activities = self.names.iter();
        table(
            "Events by activity",
            "| Activity | Events |",
            activities
                .map(|(name, number)| format!("| {} | {number} |\n", plain(name)))
                .collect(),
        );
        let decided = |decided: &Decided| {
            let (id, count) = (plain(&decided.id), decided.count());
            let row = |label: &str, taken| format!("| {id} | {label} | {taken} | {count} |\n");
            let outcomes = decided.outcomes.iter();
            let mut rows: Vec<String> = outcomes
                .map(|(label, taken)| row(&plain(label), *taken))
                .collect();
            rows.extend((decided.unclear > 0).then(|| row("*not clear*", decided.unclear)));
            rows
        };
        table(
            "Outcomes of decisions",
            "| Decision | Outcome | Times taken | Times it came up |",
            self.decisions.iter().flat_map(decided).collect(),
        );
        let lack = |l: &super::summary::Lack| {
            let (activity, missing) = (plain(&l.activity), plain(&l.missing));
            format!(
                "| {activity} | {missing} | {} | {} |\n",
                l.cases.len(),
                l.of
            )
        };
        let skips = self.skips.iter().map(|s| {
            let (id, counts) = (plain(&s.id), [s.cases, s.without, s.late, s.unclear]);
            format!("| {id} | {} |\n", counts.map(|n| n.to_string()).join(" | "))
        });
        table(
            "Skipped activities",
            "| Activity | Cases that went on | Without it | Too late | Not clear |",
            skips.collect(),
        );
        table(
            "Cases without an activity",
            "| Cases with | Without | Number | Of |",
            self.lacks.iter().map(lack).collect(),
        );
        if !self.notes.is_empty() {
            body.push_str("\n## What to know about the counts\n\n");
            for note in &self.notes {
                body.extend(["- ", &plain(note), "\n"]);
            }
        }
        let name = plain(&self.process.name);
        let link = format!("- run-of [{name}]({})\n", self.process.urn);
        body.push_str("\n## Relationships\n\n");
        body.push_str(&link);
        body
    }
}

/// A UUID of version 8, made from what identifies a record.
pub(crate) fn uuid(source: &Value) -> String {
    let digits = hex(&Sha256::digest(source.to_string()));
    let part = |from, to| digits.get(from..to).unwrap_or_default();
    format!(
        "{}-{}-8{}-8{}-{}",
        part(0, 8),
        part(8, 12),
        part(12, 15),
        part(15, 18),
        part(18, 30)
    )
}

/// The counts of one decision, as the ontology has them.
fn decision_counts(decided: &Decided) -> Value {
    let outcome =
        |(label, count): &(String, usize)| json!({"outcome_label": label, "count": count});
    let mut counts = json!({
        "decision_id": decided.id,
        "count": decided.count(),
        "outcome_counts": decided.outcomes.iter().map(outcome).collect::<Value>(),
    });
    if decided.unclear > 0 {
        counts["unclear_count"] = json!(decided.unclear);
    }
    counts
}

/// Text from a log or a record as Markdown shows it: on one line, with no character that has a
/// meaning there.
pub(crate) fn plain(text: &str) -> String {
    let mut shown = String::new();
    for sign in text.chars() {
        if matches!(
            sign,
            '\\' | '|' | '[' | ']' | '<' | '>' | '`' | '*' | '_' | '#' | '&'
        ) {
            shown.push('\\');
        }
        shown.push(if sign.is_control() { ' ' } else { sign });
    }
    shown
}

/// Adds a value as YAML, each part of it on a line that starts with `line`. Every text is in quotes,
/// so that no reader takes a date or the text `no` for something else.
pub(crate) fn yaml(value: &Value, line: &str, text: &mut String) {
    let deeper = format!("{line}  ");
    match value {
        Value::Object(parts) if !parts.is_empty() => {
            for (name, part) in parts {
                let is_plain = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                let name = if is_plain { name } else { &quoted(name) };
                text.extend([line, name, ":"]);
                yaml(part, &deeper, text);
            }
        },
        Value::Array(items) if !items.is_empty() => {
            for item in items {
                text.extend([line, "-"]);
                yaml(item, &deeper, text);
            }
        },
        Value::String(value) => text.extend([" ", &quoted(value)]),
        other => text.extend([" ", &other.to_string()]),
    }
}

/// A text as JSON writes it, which YAML reads too, but for a few signs that YAML wants escaped.
fn quoted(text: &str) -> String {
    let mut shown = String::new();
    for sign in Value::from(text).to_string().chars() {
        if matches!(
            sign,
            '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
        ) {
            let _ = write!(shown, "\\u{:04x}", u32::from(sign));
        } else {
            shown.push(sign);
        }
    }
    shown
}
