//! What a run counts, held to the process that it followed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::shown;

/// What is wrong with the version and the counts of one run.
pub(crate) fn run<'a>(records: &'a Records, record: &Record) -> Vec<String> {
    let mut found = automation(records, record);
    let version = &record.entity()["definition_version"];
    let activities = record.list("activity_counts");
    let decisions = record.list("decision_counts");
    let skipped = record.list("skipped_counts");
    if version.is_null()
        && [activities, decisions, skipped]
            .iter()
            .all(|l| l.is_empty())
    {
        return found;
    }
    let followed = processes(records, record);
    if followed.is_empty() {
        let line = "has counts or a version, but no run-of link that leads to a process";
        found.push(line.to_owned());
        return found;
    }
    let version_of = |process: &Record| shown(&process.entity()["definition_version"]);
    let is_followed = |p: &&Record| version.is_null() || version_of(p) == shown(version);
    // The set no longer holds an older version, so nobody can tell what elements it had
    let (moved_on, mut held): (Vec<&Record>, Vec<&Record>) = (followed.iter().copied())
        .partition(|p| !version.is_null() && is_older(&shown(version), &version_of(p)));
    let is_whole = moved_on.is_empty();
    let direct = paths(&records.targets(record, "run-of"));
    let is_direct = |p: &&Record| direct.contains(p.path.as_str());
    // Of the processes that share the activity that the run is of, the version tells which one it was
    if held.iter().any(|p| !is_direct(p) && is_followed(p)) {
        held.retain(|p| is_direct(p) || is_followed(p));
    }
    if is_whole && !followed.iter().any(is_followed) {
        let now: BTreeSet<String> = followed.iter().map(|p| version_of(p)).collect();
        let now: Vec<String> = now.into_iter().collect();
        found.push(format!(
            "followed version {}, which is not the version in the set and no older one; the set holds {}",
            shown(version),
            now.join(", ")
        ));
    }
    let parts_of = |processes: &[&'a Record]| -> Vec<&'a Record> {
        let parts = processes.iter();
        parts
            .flat_map(|p| records.targets(p, "has-element"))
            .collect()
    };
    let (parts, changed) = (parts_of(&held), parts_of(&moved_on));
    let part = |kind: &str, id: &str| {
        let is_it = |p: &&&Record| p.kind() == kind && !id.is_empty() && p.id() == id;
        // An element of a process that has moved on may have changed with it
        let is_changed = changed.iter().any(|p| is_it(&p));
        let mut parts = parts.iter().filter(|_| !is_changed);
        parts.find(is_it).copied()
    };
    for (rows, counts) in [
        (activities, "counts activity"),
        (skipped, "counts the skips of activity"),
    ] {
        let counted = named(rows, "activity_id");
        let twice = repeated(&counted).into_iter();
        found.extend(twice.map(|id| format!("{counts} {id} more than once")));
        let counted: BTreeSet<String> = counted.into_iter().collect();
        let unknown = counted
            .iter()
            .filter(|id| is_whole && part("process-activity", id).is_none());
        found.extend(
            unknown.map(|id| format!("{counts} {id}, which is no activity of the process")),
        );
    }
    let cases = number(&record.entity()["case_count"]);
    found.extend(skipped.iter().filter_map(|row| skips(row, cases)));
    let twice = repeated(&named(decisions, "decision_id")).into_iter();
    found.extend(twice.map(|id| format!("counts decision {id} more than once")));
    for row in decisions {
        let id = shown(&row["decision_id"]);
        let split = part("decision-point", &id).filter(|d| d.text("direction") == "split");
        if is_whole && split.is_none() {
            found.push(format!(
                "counts decision {id}, which is no split of the process"
            ));
        } else {
            found.extend(decision(&id, row, split));
        }
    }
    found
}

/// What is wrong with what a run says about an automation.
fn automation(records: &Records, record: &Record) -> Vec<String> {
    let mut found = Vec::new();
    let id = &record.entity()["automation_id"];
    let departures = record.list("departures");
    let fields = ["open_case_count", "other_records_count", "departures"];
    if id.is_null() {
        let mut fields = fields
            .iter()
            .filter(|name| !record.entity()[**name].is_null());
        found.extend(
            fields
                .next()
                .map(|name| format!("has {name}, but names no automation_id")),
        );
        return found;
    }
    let sheet = records.by_id(&shown(id));
    if sheet.is_none_or(|one| one.kind() != "automation-specification") {
        found.push(format!(
            "is of the automation {}, which is not in the set",
            shown(id)
        ));
    }
    let Some(cases) = number(&record.entity()["case_count"]) else {
        found.push("is of an automation, but has no case_count".to_owned());
        return found;
    };
    let [open, others] = ["open_case_count", "other_records_count"]
        .map(|name| number(&record.entity()[name]).unwrap_or_default());
    if open + others > cases {
        found.push(format!("open_case_count and other_records_count add up to {}, more than its case_count {cases}", open + others));
    }
    let names: Vec<String> = departures
        .iter()
        .map(|row| format!("{}: {}", shown(&row["reason"]), shown(&row["operation"])))
        .collect();
    for (name, row) in names.iter().zip(departures) {
        let known = cases - others;
        if let Some(count) = number(&row["case_count"]).filter(|count| *count > known) {
            found.push(format!("the departure {name} has the case_count {count}, more than the {known} cases that were held against the records"));
        }
    }
    let twice = repeated(&names).into_iter();
    found.extend(twice.map(|name| format!("has the departure {name} more than once")));
    found
}

fn paths<'a>(records: &[&'a Record]) -> BTreeSet<&'a str> {
    records.iter().map(|r| r.path.as_str()).collect()
}

/// The processes that a run is of, directly or by one of their activities.
fn processes<'a>(records: &'a Records, run: &Record) -> Vec<&'a Record> {
    let of = paths(&records.targets(run, "run-of"));
    let is_of = |process: &&Record| {
        let mut parts = records.targets(process, "has-element").into_iter();
        of.contains(process.path.as_str()) || parts.any(|p| of.contains(p.path.as_str()))
    };
    let all = records.iter().filter(|r| r.kind() == "process-definition");
    all.filter(is_of).collect()
}

/// What is wrong with the counts of the cases that lack an activity, in a run of this many cases.
fn skips(row: &Value, cases: Option<f64>) -> Option<String> {
    let id = shown(&row["activity_id"]);
    let count = number(&row["case_count"])?;
    if let Some(cases) = cases.filter(|cases| count > *cases) {
        return Some(format!(
            "the skips of {id} have the case_count {count}, more than the {cases} of the run"
        ));
    }
    let names = ["without_count", "late_count", "unclear_count"];
    let numbers: Option<Vec<f64>> = names.iter().map(|name| number(&row[*name])).collect();
    let sum = numbers?.iter().fold(0.0, |sum, number| sum + number);
    (sum > count).then(|| {
        format!(
            "the skipped, late and unclear cases of {id} add up to {sum}, more than its case_count {count}"
        )
    })
}

/// What is wrong with the counts of one decision. Without its split, only what holds for every kind.
fn decision(id: &str, row: &Value, split: Option<&Record>) -> Vec<String> {
    let rows = row["outcome_counts"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let labels = named(rows, "outcome_label");
    let twice = repeated(&labels).into_iter();
    let mut found: Vec<String> = twice
        .map(|label| format!("counts outcome {label} of {id} more than once"))
        .collect();
    if let Some(split) = split {
        let own: BTreeSet<String> = named(split.list("outcomes"), "label").into_iter().collect();
        let counted: BTreeSet<String> = labels.iter().cloned().collect();
        let unknown = counted.difference(&own);
        found.extend(
            unknown.map(|label| format!("counts outcome {label} of {id}, which it does not have")),
        );
        let left_out = own.difference(&counted);
        found.extend(left_out.map(|label| format!("has no count for outcome {label} of {id}")));
    }
    // The check against the ontology reports a number that is missing or of the wrong kind
    let numbers: Option<Vec<f64>> = rows.iter().map(|o| number(&o["count"])).collect();
    let unclear = match &row["unclear_count"] {
        Value::Null => Some(0.0),
        other => number(other),
    };
    if let (true, Some(numbers), Some(unclear), Some(count)) =
        (found.is_empty(), numbers, unclear, number(&row["count"]))
    {
        let kind = split.map_or("", |s| s.text("gateway_kind"));
        return sums(id, kind, count, unclear, &labels, &numbers);
    }
    found
}

/// Whether the counts of the outcomes fit how often the decision came up.
fn sums(
    id: &str,
    kind: &str,
    count: f64,
    unclear: f64,
    labels: &[String],
    numbers: &[f64],
) -> Vec<String> {
    let clear = count - unclear;
    if clear < 0.0 {
        return vec![format!(
            "{id} has the count {count}, but the higher unclear_count {unclear}"
        )];
    }
    let times = format!("{clear}, the times that its outcome is clear");
    let sum = numbers.iter().fold(0.0, |sum, number| sum + number);
    if matches!(kind, "exclusive" | "event-based") {
        let line = format!("the outcomes of {id} add up to {sum}, not to {times}");
        let is_other = sum.total_cmp(&clear).is_ne();
        return if is_other { vec![line] } else { Vec::new() };
    }
    let mut found = Vec::new();
    if kind == "inclusive" && sum < clear {
        found.push(format!(
            "the outcomes of {id} add up to {sum}, less than {times}"
        ));
    }
    for (label, number) in labels.iter().zip(numbers) {
        let than = if kind == "parallel" && *number < clear {
            "less than"
        } else if *number > clear {
            "more than"
        } else {
            continue;
        };
        found.push(format!(
            "outcome {label} of {id} has the count {number}, {than} {times}"
        ));
    }
    found
}

/// A number, with 0 for -0, which would be another value in a message.
fn number(value: &Value) -> Option<f64> {
    value.as_f64().map(|number| number + 0.0)
}

fn named(rows: &[Value], name: &str) -> Vec<String> {
    rows.iter().map(|row| shown(&row[name])).collect()
}

/// Each name that is there more than once.
fn repeated(names: &[String]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let twice = names.iter().filter(|name| !seen.insert(*name));
    twice.cloned().collect()
}

/// Whether the runs of a process can have followed this version, and if so, whether it is the one
/// that the records hold now, and no older one.
pub(crate) fn version_now(process: &Record, version: &str) -> Option<bool> {
    let now = &process.entity()["definition_version"];
    if now.is_null() || version.is_empty() {
        return None;
    }
    let now = shown(now);
    let is_now = now == version;
    (is_now || is_older(version, &now)).then_some(is_now)
}

/// Whether a version comes before another: numbers divided by dots or hyphens, perhaps after a `v`.
fn is_older(version: &str, than: &str) -> bool {
    let parts = |text: &str| -> Option<Vec<(usize, String)>> {
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let number = |part: &str| {
            let is_number = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            // Sorted by length first, digits sort as numbers of any size do
            let digits = part.trim_start_matches('0');
            is_number.then(|| (digits.len(), digits.to_owned()))
        };
        text.split(['.', '-']).map(number).collect()
    };
    let (Some(mut one), Some(mut other)) = (parts(version), parts(than)) else {
        return false;
    };
    let length = one.len().max(other.len());
    one.resize(length, (0, String::new()));
    other.resize(length, (0, String::new()));
    one < other
}

/// The log names that belong to more than one activity of a process. The same own name of two
/// activities, neither with a list, says nothing about a log.
pub(crate) fn shared_log_names(records: &Records, process: &Record) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut names: BTreeMap<&str, (Vec<&Record>, bool)> = BTreeMap::new();
    let mut parts = records.targets(process, "has-element");
    parts.retain(|p| p.kind() == "process-activity" && seen.insert(p.path.as_str()));
    for part in parts {
        let is_list = part.entity()["log_names"].is_array();
        let list = part.list("log_names").iter().filter_map(Value::as_str);
        let own = (!is_list).then(|| part.text("name"));
        for name in list.chain(own) {
            let (steps, listed) = names.entry(name).or_default();
            if steps.last().is_none_or(|last| last.path != part.path) {
                steps.push(part);
            }
            *listed |= is_list;
        }
    }
    let shared = names
        .into_iter()
        .filter(|(_, (steps, listed))| *listed && steps.len() > 1);
    let line = |(name, (steps, _)): (&str, (Vec<&Record>, bool))| {
        let steps: Vec<&str> = steps.iter().map(|step| step.name()).collect();
        let steps = steps.join(", ");
        format!("log name {name} belongs to more than one activity: {steps}")
    };
    shared.map(line).collect()
}
