//! What the runs of a process show against its definition.

use serde_json::Value;

use super::against::has;
use super::sides::{Side, with_quotes};
use super::{
    Claim, Difference, Found, MISSING, ORDER, Said, by_name, is_run, named, plain, quoted,
};
use crate::Records;
use crate::records::Record;
use crate::rules::shown;

/// Adds what the runs of the first definition show.
pub(super) fn compare<'a>(records: &'a Records, first: &Side<'a>, found: &mut Found<'a>) {
    let is_of = |run: &&Record| {
        let of = records.targets(run, "run-of");
        is_run(run) && of.iter().any(|one| one.path == first.definition.path)
    };
    for run in by_name(records.iter().filter(is_of)) {
        let run = Run {
            records,
            first,
            record: run,
        };
        for part in &first.parts {
            if part.kind() != "process-activity" {
                let why = "a log shows only whether and when an activity was done";
                found.left.add(why, [*part]);
            }
        }
        run.skips(found);
        run.doubts(found);
    }
}

struct Run<'a, 'c> {
    records: &'a Records,
    first: &'c Side<'a>,
    record: &'a Record,
}

/// In how many cases a row of `skipped_counts` has this, if in any.
fn cases(row: &Value, name: &str) -> Option<String> {
    let number = row[name].as_u64().filter(|number| *number > 0)?;
    let all = shown(&row["case_count"]);
    Some(format!("{number} of {all} cases that went on"))
}

impl<'a> Run<'a, '_> {
    /// The element of the definition with the `entity_id` in this part of a row.
    fn element(&self, id: &Value) -> Option<&'a Record> {
        let id = id.as_str().filter(|id| !id.is_empty())?;
        let mut parts = self.first.parts.iter().copied();
        parts.find(|part| part.id() == id)
    }

    /// The activities that no row of this run says anything about.
    fn without_row(&self, found: &mut Found<'a>) {
        let rows = self.record.list("skipped_counts");
        for part in &self.first.parts {
            let mut rows = rows.iter();
            let has_row = rows.any(|row| row["activity_id"].as_str() == Some(part.id()));
            if part.kind() == "process-activity" && !has_row {
                let why = "the summary of a run has no row in `skipped_counts` for them";
                found.left.add(why, [*part]);
            }
        }
    }

    /// The steps that were left out or came too late.
    fn skips(&self, found: &mut Found<'a>) {
        let run = self.record.name();
        if self.record.entity()["skipped_counts"].is_array() {
            self.without_row(found);
        } else {
            let why = format!("{run} does not say which steps were skipped. Import its log again");
            found.unsure([self.record], why);
        }
        for row in self.record.list("skipped_counts") {
            let Some(step) = self.element(&row["activity_id"]) else {
                let why = "a row in `skipped_counts` names an activity that is not compared";
                found.left.add(why, [self.record]);
                continue;
            };
            let name = named(step);
            if let Some(cases) = cases(row, "without_count") {
                let theirs = format!("{cases}, the log has no {name}");
                let question = format!("Is {name} always done?");
                self.differ(found, step, MISSING, question, [has(step), theirs]);
            }
            if let Some(cases) = cases(row, "late_count") {
                let ours = format!("{name} comes before every step that needs it");
                let theirs = format!("{cases}, the log has {name} only after a later step");
                let question = format!("Is {name} done in time?");
                self.differ(found, step, ORDER, question, [ours, theirs]);
            }
            if let Some(cases) = cases(row, "unclear_count") {
                let why = format!(
                    "{run}: in {cases}, the log does not show whether {name} was done in time"
                );
                found.unsure([step, self.record], why);
            }
        }
    }

    /// Adds a difference, unless the runs followed another version. `theirs` goes on after "in".
    fn differ(
        &self,
        found: &mut Found<'a>,
        step: &'a Record,
        kind: &'static str,
        name: String,
        [ours, theirs]: [String; 2],
    ) {
        let followed = &self.record.entity()["definition_version"];
        let now = shown(&self.first.definition.entity()["definition_version"]);
        if !followed.is_null() && shown(followed) != now {
            let why = format!(
                "{} followed version {}, not {now}: in {theirs}",
                self.record.name(),
                shown(followed)
            );
            found.unsure([step, self.record], why);
            return;
        }
        let said = Said {
            claims: vec![Claim {
                text: format!("In {theirs}"),
                evidence: self.record,
            }],
            evidence: vec![self.record],
        };
        let topic = if kind == ORDER { "of a run" } else { "" };
        let difference = Difference {
            kind,
            topic: topic.to_owned(),
            name,
            ours: vec![step],
            theirs: Vec::new(),
            we_say: with_quotes(self.records, step, &ours, ""),
            they_say: vec![(self.record, said)],
        };
        found.add(
            difference,
            [self.first.title(), self.record.name().to_owned()],
        );
    }

    /// What the import left open.
    fn doubts(&self, found: &mut Found<'a>) {
        let run = self.record.name();
        for row in self.record.list("activity_counts") {
            let step = self.element(&row["activity_id"]);
            if let Some(step) = step.filter(|_| row["count"].as_u64() == Some(0)) {
                let name = named(step);
                let why =
                    format!("{run} has no event of {name}. They may have another name in the log");
                found.unsure([step, self.record], why);
            }
        }
        for row in self.record.list("decision_counts") {
            let unclear = row["unclear_count"].as_u64().unwrap_or_default();
            let decision = self.element(&row["decision_id"]);
            if let Some(decision) = decision.filter(|_| unclear > 0) {
                let (count, name) = (shown(&row["count"]), named(decision));
                let why = format!(
                    "{run}: {unclear} of {count} times, the log does not show how {name} was decided"
                );
                found.unsure([decision, self.record], why);
            }
        }
        let of_process = self.records.targets(self.first.definition, "has-element");
        let is_step = |name: &&Value| {
            let mut steps = of_process
                .iter()
                .filter(|one| one.kind() != "process-activity");
            let name = name.as_str().map(plain);
            steps.any(|one| Some(plain(one.text("name"))) == name)
        };
        let names = self.record.list("unmatched_activities").iter();
        for name in names.filter(|name| !is_step(name)) {
            let name = quoted(&shown(name));
            let why =
                format!("{run} has events with the name {name}, which belongs to no activity");
            found.unsure([self.record], why);
        }
    }
}
