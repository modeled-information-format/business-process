//! What the runs of a process show against its definition.

use serde_json::Value;

use super::against::has;
use super::sides::{Side, with_quotes};
use super::{
    CONDITION, Claim, Difference, EXTRA, Found, MISSING, ORDER, Open, PERFORMER, Said, by_name,
    in_list, is_run, named, plain,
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
        if !run.record.entity()["automation_id"].is_null() {
            run.departures(found);
            continue;
        }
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

/// The kind of disagreement that a departure is, and the departure in words, after the operation.
fn departure(reason: &str) -> (&'static str, &'static str) {
    match reason {
        "forbidden" => (EXTRA, "although it is forbidden"),
        "not-permitted" => (EXTRA, "although no rule permits it"),
        "out-of-order" => (ORDER, "when it was not the next step"),
        "unfinished" => (MISSING, "left out of a case that was finished"),
        "approval-needed" => (PERFORMER, "without the approval that it needs"),
        "stopped" => (CONDITION, "after a person stopped it"),
        "case-ended" => (CONDITION, "after the case was over"),
        "not-started" => (CONDITION, "in a case that was not started"),
        "wrong-start" => (CONDITION, "in a case that came from the wrong place"),
        "half-finished" => (CONDITION, "after a change that gave no answer"),
        "missing-input" => (CONDITION, "without an input that it needs"),
        "other-value" => (CONDITION, "with another value than the case has"),
        "unknown-input" => (CONDITION, "with a value that nothing in the case gave"),
        "not-allowed-value" => (CONDITION, "with a value that the process does not allow"),
        "stop-rule" => (CONDITION, "although a stop rule held"),
        "duplicate" => (CONDITION, "for work that was done before"),
        _ => (CONDITION, "for a reason that this version does not know"),
    }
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
                self.differ(found, &[step], (MISSING, ""), question, [has(step), theirs]);
            }
            if let Some(cases) = cases(row, "late_count") {
                let ours = format!("{name} comes before every step that needs it");
                let theirs = format!("{cases}, the log has {name} only after a later step");
                let question = format!("Is {name} done in time?");
                self.differ(
                    found,
                    &[step],
                    (ORDER, "of a run"),
                    question,
                    [ours, theirs],
                );
            }
            if let Some(cases) = cases(row, "unclear_count") {
                let why = format!(
                    "{run}: in {cases}, the log does not show whether {name} was done in time"
                );
                found.unsure([step, self.record], why);
            }
        }
    }

    /// Adds a difference, unless the runs followed another version. `ours` is what the sources of each step
    /// say, or empty if they only say that there is this step. `theirs` goes on after "in".
    fn differ(
        &self,
        found: &mut Found<'a>,
        steps: &[&'a Record],
        (kind, topic): (&'static str, &str),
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
            found.unsure(steps.iter().copied().chain([self.record]), why);
            return;
        }
        let said = Said {
            claims: vec![Claim {
                text: format!("In {theirs}"),
                evidence: self.record,
            }],
            evidence: vec![self.record],
        };
        let mut we_say = Said::default();
        for step in steps {
            let ours = if ours.is_empty() { &has(step) } else { &ours };
            let said = with_quotes(self.records, step, ours, "");
            we_say.claims.extend(said.claims);
            we_say.evidence.extend(said.evidence);
        }
        let difference = Difference {
            kind,
            topic: topic.to_owned(),
            name,
            ours: steps.to_vec(),
            theirs: Vec::new(),
            we_say,
            they_say: vec![(self.record, said)],
        };
        found.add(
            difference,
            [self.first.title(), self.record.name().to_owned()],
        );
    }

    /// What an automation did that its approved specification does not allow.
    fn departures(&self, found: &mut Found<'a>) {
        let run = self.record.name();
        let id = self.record.text("automation_id");
        let sheet = self.records.by_id(id);
        let work = sheet.map(|sheet| self.records.targets(sheet, "automates"));
        let mut work = by_name(work.unwrap_or_default().into_iter());
        work.retain(|one| self.first.parts.iter().any(|part| part.path == one.path));
        let is_work = |part: &&&Record| work.iter().any(|one| one.path == part.path);
        for part in self.first.parts.iter().filter(|part| !is_work(part)) {
            let why = "the log of an automation shows only the work that it does";
            found.left.add(why, [*part]);
        }
        if work.is_empty() {
            let why =
                format!("{run} is of the automation {id}, which does no work of this process");
            found.unsure([self.record], why);
            return;
        }
        let all = shown(&self.record.entity()["case_count"]);
        for (field, words) in [
            ("open_case_count", "have no end yet"),
            (
                "other_records_count",
                "began with other records, so nothing else is known about them",
            ),
        ] {
            let count = self.record.entity()[field].as_u64().unwrap_or_default();
            if count > 0 {
                let why = format!("{run}: {count} of {all} cases {words}");
                found.unsure([self.record], why);
            }
        }
        for row in self.record.list("departures") {
            let (reason, operation) = (shown(&row["reason"]), shown(&row["operation"]));
            let (kind, words) = departure(&reason);
            // The sources tell of the work. Only the control sheet says what the automation may do
            let theirs = format!(
                "{} of {all} cases, {id} did this, which its approved specification does not allow: {operation}, {words}",
                shown(&row["case_count"])
            );
            let name = format!("Why did this happen in {id}: {operation}, {words}?");
            let topic = format!("of the automation {id}: {reason}, {operation}");
            self.differ(found, &work, (kind, &topic), name, [String::new(), theirs]);
        }
    }

    /// What the import left open.
    fn doubts(&self, found: &mut Found<'a>) {
        let run = self.record.name();
        let counts = self.record.list("activity_counts").iter();
        let counts = counts.filter(|row| row["count"].as_u64() == Some(0));
        let steps: Vec<&Record> = counts
            .filter_map(|row| self.element(&row["activity_id"]))
            .collect();
        let names = steps.iter().map(|step| in_list(step)).collect();
        self.nameless(
            found,
            steps,
            "no event of these activities. Each may have another name in the log",
            ("Activities without an event", names),
        );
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
        let names = names.filter(|name| !is_step(name)).map(shown).collect();
        self.nameless(
            found,
            Vec::new(),
            "events with these names, which belong to no activity",
            ("Names in the log", names),
        );
    }

    /// Adds names that only lack a match as one entry, if there are any. The run "has" `what`.
    fn nameless(
        &self,
        found: &mut Found<'a>,
        elements: Vec<&'a Record>,
        what: &str,
        (of, names): (&str, Vec<String>),
    ) {
        if !names.is_empty() {
            found.open.push(Open {
                elements: by_name(elements.into_iter().chain([self.record])),
                why: format!("{} has {what}", self.record.name()),
                lists: vec![(of.to_owned(), names)],
                ..Open::default()
            });
        }
    }
}
