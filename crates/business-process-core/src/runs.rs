//! What a run counts, held to the process that it followed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::shown;

/// What is wrong with the version and the counts of one run.
pub(crate) fn run(records: &Records, record: &Record) -> Vec<String> {
    let version = &record.entity()["definition_version"];
    let activities = record.list("activity_counts");
    let decisions = record.list("decision_counts");
    if version.is_null() && activities.is_empty() && decisions.is_empty() {
        return Vec::new();
    }
    let followed = processes(records, record);
    if followed.is_empty() {
        let line = "has counts or a version, but no run-of link that leads to a process";
        return vec![line.to_owned()];
    }
    let mut found = Vec::new();
    let version_of = |process: &Record| shown(&process.entity()["definition_version"]);
    let is_followed = |p: &&Record| version.is_null() || version_of(p) == shown(version);
    let mut held: Vec<&Record> = followed.iter().copied().filter(is_followed).collect();
    let now: BTreeSet<String> = followed.iter().map(|p| version_of(p)).collect();
    if held.is_empty() && !now.iter().any(|now| is_older(&shown(version), now)) {
        let now: Vec<String> = now.into_iter().collect();
        found.push(format!(
            "followed version {}, which is not the version in the set and no older one; the set holds {}",
            shown(version),
            now.join(", ")
        ));
        held = followed;
    }
    // The set no longer holds an older version, so nobody can tell what elements it had
    let is_held = !held.is_empty();
    let parts: Vec<&Record> = (held.iter())
        .flat_map(|p| records.targets(p, "has-element"))
        .collect();
    let part = |kind: &str, id: &str| {
        let mut parts = parts.iter().copied();
        parts.find(|p| p.kind() == kind && !id.is_empty() && p.id() == id)
    };
    let counted = named(activities, "activity_id");
    let twice = repeated(&counted).into_iter();
    found.extend(twice.map(|id| format!("counts activity {id} more than once")));
    let counted: BTreeSet<String> = counted.into_iter().collect();
    let unknown = counted
        .iter()
        .filter(|id| is_held && part("process-activity", id).is_none());
    found.extend(
        unknown.map(|id| format!("counts activity {id}, which is no activity of the process")),
    );
    let twice = repeated(&named(decisions, "decision_id")).into_iter();
    found.extend(twice.map(|id| format!("counts decision {id} more than once")));
    for row in decisions {
        let id = shown(&row["decision_id"]);
        let split = part("decision-point", &id).filter(|d| d.text("direction") == "split");
        if is_held && split.is_none() {
            found.push(format!(
                "counts decision {id}, which is no split of the process"
            ));
        } else {
            found.extend(decision(&id, row, split));
        }
    }
    found
}

/// The processes that a run is of, directly or by one of their activities.
fn processes<'a>(records: &'a Records, run: &Record) -> Vec<&'a Record> {
    let of = records.targets(run, "run-of");
    let of: BTreeSet<&str> = of.iter().map(|r| r.path.as_str()).collect();
    let is_of = |process: &&Record| {
        let mut parts = records.targets(process, "has-element").into_iter();
        of.contains(process.path.as_str()) || parts.any(|p| of.contains(p.path.as_str()))
    };
    let all = records.iter().filter(|r| r.kind() == "process-definition");
    all.filter(is_of).collect()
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
    let numbers: Option<Vec<f64>> = rows.iter().map(|o| o["count"].as_f64()).collect();
    let unclear = match &row["unclear_count"] {
        Value::Null => Some(0.0),
        other => other.as_f64(),
    };
    if let (true, Some(numbers), Some(unclear), Some(count)) =
        (found.is_empty(), numbers, unclear, row["count"].as_f64())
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
            "{id} came up {count} times, but is unclear {unclear} times"
        )];
    }
    let times = format!("{clear}, the times that its outcome is clear");
    let sum: f64 = numbers.iter().sum();
    if matches!(kind, "exclusive" | "event-based") {
        let line = format!("the outcomes of {id} add up to {sum}, not to {times}");
        let is_same = sum.total_cmp(&clear).is_eq();
        return if is_same { Vec::new() } else { vec![line] };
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

fn named(rows: &[Value], name: &str) -> Vec<String> {
    rows.iter().map(|row| shown(&row[name])).collect()
}

/// Each name that is there more than once.
fn repeated(names: &[String]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let twice = names.iter().filter(|name| !seen.insert(*name));
    twice.cloned().collect()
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
