//! The rules that need the whole set of records.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::records::Record;
use crate::{Flow, Gateway, Records, Step, check_splits};

const FLOW: [&str; 3] = ["process-activity", "decision-point", "process-event"];
const NEEDS_EVIDENCE: [&str; 6] = [
    "process-activity",
    "decision-point",
    "process-event",
    "process-exception",
    "process-definition",
    "process-rule",
];

/// Every problem in the records as a process, each with the file it is in.
pub fn check_processes(records: &Records) -> Vec<String> {
    let mut found = identifiers(records);
    for record in records.iter() {
        let lines = match record.kind() {
            "process-definition" => definition(records, record),
            "decision-point" => split(records, record),
            "process-activity" => activity(records, record),
            "source-disagreement" => disagreement(records, record),
            "process-rule" => rule(records, record),
            "process-run" => run(records, record),
            "automation-specification" => automation(records, record),
            _ => Vec::new(),
        };
        let lines = lines.into_iter().chain(evidence(records, record));
        let lines = lines.chain(records.missing(record));
        found.extend(lines.map(|line| format!("{}: {line}", record.path)));
    }
    found
}

/// Identifiers that are missing or used twice.
fn identifiers(records: &Records) -> Vec<String> {
    let mut found = Vec::new();
    let mut first = BTreeMap::new();
    for record in records.iter() {
        let path = &record.path;
        let id = record.urn.strip_prefix("urn:mif:").unwrap_or_default();
        let entity = record.id();
        if id.is_empty() {
            found.push(format!("{path}: has no id"));
        }
        if entity.is_empty() {
            found.push(format!("{path}: has no entity_id"));
        }
        for (name, value, key) in [
            ("id", id, record.address()),
            ("entity_id", entity, entity.to_owned()),
        ] {
            if value.is_empty() {
                continue;
            }
            if let Some(other) = first.get(&(name, key.clone())) {
                found.push(format!("{path}: {name} {value} is also in {other}"));
            } else {
                first.insert((name, key), path);
            }
        }
    }
    found
}

fn has(records: &Records, record: &Record, link: &str) -> bool {
    !records.targets(record, link).is_empty()
}

/// A value as a person would write it.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "nothing".to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn evidence(records: &Records, record: &Record) -> Option<String> {
    let past_draft = !matches!(record.text("status"), "draft" | "proposed");
    let missing = NEEDS_EVIDENCE.contains(&record.kind())
        && past_draft
        && !has(records, record, "evidenced-by");
    missing.then(|| "is past draft but has no evidenced-by link".to_owned())
}

fn definition(records: &Records, record: &Record) -> Vec<String> {
    let mut found = Vec::new();
    if !has(records, record, "process-owned-by") {
        found.push("has no process-owned-by link".to_owned());
    }
    let parts = records.targets(record, "has-element");
    let ordered = matches!(record.text("flow_style"), "" | "ordered");
    if !ordered || parts.is_empty() {
        return found;
    }
    let members: BTreeSet<&str> = parts.iter().map(|p| p.path.as_str()).collect();
    let flow: Vec<&Record> = (parts.into_iter())
        .filter(|p| FLOW.contains(&p.kind()))
        .collect();
    let at = |place: &str| -> Vec<&Record> {
        let events = flow.iter().filter(|p| p.kind() == "process-event");
        let there = events.filter(|p| p.text("event_position") == place);
        there.copied().collect()
    };
    let starts = at("start");
    let ends: BTreeSet<&str> = at("end").iter().map(|p| p.path.as_str()).collect();
    if starts.is_empty() {
        found.push("has no start event".to_owned());
    }
    if ends.is_empty() {
        found.push("has no end event".to_owned());
    }
    let handlers = handlers(records);
    let reached = reachable(records, &starts, &handlers);
    let seen: BTreeSet<&str> = reached.iter().map(|p| p.path.as_str()).collect();
    for part in &flow {
        if ends.contains(part.path.as_str()) && has(records, part, "followed-by") {
            found.push(format!("{} is an end event but leads on", part.name()));
        }
        if !starts.is_empty() && !seen.contains(part.path.as_str()) {
            found.push(format!(
                "{} cannot be reached from a start event",
                part.name()
            ));
        }
        if !ends.contains(part.path.as_str()) && !has(records, part, "followed-by") {
            found.push(format!(
                "{} leads nowhere and is not an end event",
                part.name()
            ));
        }
    }
    let outside = reached
        .iter()
        .filter(|p| !members.contains(p.path.as_str()));
    found.extend(outside.map(|p| format!("{} is in the flow but is not an element", p.name())));
    found.extend(check_splits(&flow_of(records, &reached, &handlers)));
    found
}

/// The activities that handle the exceptions of each step, by the file of the step.
type Handlers<'a> = BTreeMap<&'a str, Vec<&'a Record>>;

fn handlers(records: &Records) -> Handlers<'_> {
    let mut found = Handlers::new();
    for exception in records.iter().filter(|r| r.kind() == "process-exception") {
        for step in records.targets(exception, "exception-of") {
            let activities = records.targets(exception, "handled-by-activity");
            found
                .entry(step.path.as_str())
                .or_default()
                .extend(activities);
        }
    }
    found
}

fn reachable<'a>(
    records: &'a Records,
    starts: &[&'a Record],
    handlers: &Handlers<'a>,
) -> Vec<&'a Record> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    let mut todo = starts.to_vec();
    while let Some(here) = todo.pop() {
        if seen.insert(here.path.as_str()) {
            found.push(here);
            todo.extend(records.targets(here, "followed-by"));
            todo.extend(handlers.get(here.path.as_str()).into_iter().flatten());
        }
    }
    found.sort_by_key(|r| r.path.as_str());
    found
}

fn flow_of(records: &Records, parts: &[&Record], handlers: &Handlers<'_>) -> Flow {
    let mut flow = Flow::default();
    for part in parts {
        let gateway = match part.text("gateway_kind") {
            "parallel" => Gateway::Parallel,
            "inclusive" => Gateway::Inclusive,
            _ => Gateway::Exclusive,
        };
        let step = match (
            part.kind(),
            part.text("event_position"),
            part.text("direction"),
        ) {
            ("process-event", "start", _) => Step::Start,
            ("process-event", "end", _) => Step::End,
            ("decision-point", _, "split") => Step::Split(gateway),
            ("decision-point", _, "join") => Step::Join(gateway),
            _ => Step::Work,
        };
        flow.step(records.label(part), step);
        for next in records.targets(part, "followed-by") {
            flow.link(records.label(part), records.label(next));
        }
        for handler in handlers.get(part.path.as_str()).into_iter().flatten() {
            flow.depart(records.label(part), records.label(handler));
        }
    }
    flow
}

/// The name of a step in the form in which two are compared: an address without capitals.
fn comparable(name: &str) -> String {
    let address = name.to_lowercase();
    if address.starts_with("urn:mif:") {
        address
    } else {
        name.to_owned()
    }
}

/// The names by the form in which they are compared, each as it is first written.
fn written(names: impl Iterator<Item = String>) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for name in names {
        found.entry(comparable(&name)).or_insert(name);
    }
    found
}

fn split(records: &Records, record: &Record) -> Vec<String> {
    if record.text("direction") != "split" {
        return Vec::new();
    }
    let mut found = Vec::new();
    let outcomes = record.list("outcomes");
    if outcomes.len() < 2 {
        found.push("is a split with fewer than two outcomes".to_owned());
    }
    let target = |outcome: &Value| shown(&outcome["target_id"]);
    let named = written(outcomes.iter().map(target));
    let linked =
        written((records.targets(record, "followed-by").iter()).map(|t| t.name().to_owned()));
    if matches!(record.text("gateway_kind"), "parallel" | "inclusive") {
        let leading =
            |key: &str| (outcomes.iter().filter(|o| comparable(&target(o)) == key)).count();
        let repeated = (named.iter()).filter(|(key, _)| *key != "nothing" && leading(key) > 1);
        found.extend(repeated.map(|(_, target)| {
            format!("more than one outcome leads to {target}, so it can run more than once")
        }));
    }
    let missing = named.iter().filter(|(key, _)| !linked.contains_key(*key));
    found.extend(missing.map(|(_, m)| format!("outcome target {m} has no followed-by link")));
    let extra = linked.iter().filter(|(key, _)| !named.contains_key(*key));
    found.extend(extra.map(|(_, e)| format!("followed-by link to {e} has no outcome")));
    found
}

fn activity(records: &Records, record: &Record) -> Vec<String> {
    let mut found = Vec::new();
    if !has(records, record, "activity-performed-by") {
        found.push("has no activity-performed-by link".to_owned());
    }
    if record.text("activity_type") == "subprocess" && !has(records, record, "decomposed-as") {
        found.push("is a subprocess with no decomposed-as link".to_owned());
    }
    found
}

/// The names in `names` that no record has.
fn unknown<'a>(records: &Records, names: impl Iterator<Item = &'a Value>) -> Vec<String> {
    names
        .map(shown)
        .filter(|n| records.by_id(n).is_none())
        .collect()
}

fn disagreement(records: &Records, record: &Record) -> Vec<String> {
    let claims = record.list("claims").iter().map(|c| &c["evidence_id"]);
    let mut found: Vec<String> = (unknown(records, claims).iter())
        .map(|e| format!("claim names evidence {e}, which is not in the set"))
        .collect();
    for named in record
        .list("claims")
        .iter()
        .map(|c| shown(&c["evidence_id"]))
    {
        let kind = records.by_id(&named).map_or("process-run", Record::kind);
        if !matches!(kind, "evidence-item" | "process-run") {
            found.push(format!("claim names {named}, which is no evidence or run"));
        }
    }
    if record.text("resolution_state") != "open" && !has(records, record, "decided-by") {
        found.push("is settled but has no decided-by link".to_owned());
    }
    found
}

fn rule(records: &Records, record: &Record) -> Vec<String> {
    let names = unknown(records, record.list("applies_to_ids").iter());
    let line = |n| format!("applies to {n}, which is not in the set");
    names.into_iter().map(line).collect()
}

fn run(records: &Records, record: &Record) -> Vec<String> {
    let is_outcome = |share: &&Value| {
        let decision = share["decision_id"]
            .as_str()
            .and_then(|id| records.by_id(id));
        let outcomes = decision.map_or(&[][..], |d| d.list("outcomes"));
        outcomes
            .iter()
            .any(|o| shown(&o["label"]) == shown(&share["outcome_label"]))
    };
    let shares = record.list("outcome_shares").iter();
    let wrong = shares.filter(|s| !is_outcome(s));
    let line = |s: &Value| {
        let (decision, label) = (shown(&s["decision_id"]), shown(&s["outcome_label"]));
        format!("share names {decision} {label}, which is no outcome")
    };
    wrong.map(line).collect()
}

fn automation(records: &Records, record: &Record) -> Vec<String> {
    let mut found = Vec::new();
    let source = record.text("source_definition_id");
    let made_from = shown(&record.entity()["source_definition_version"]);
    let now = records
        .by_id(source)
        .map(|d| &d.entity()["definition_version"]);
    let now = shown(now.unwrap_or(&Value::Null));
    if now == "nothing" || made_from != now {
        let source = if source.is_empty() { "nothing" } else { source };
        found.push(format!(
            "was made from {source} version {made_from}; the set holds {now}"
        ));
    }
    let cases = record.list("test_cases").iter();
    let steps = cases
        .filter_map(|case| case["expected_path"].as_array())
        .flatten();
    let line = |step| format!("a test case passes through {step}, which is not in the set");
    found.extend(unknown(records, steps).into_iter().map(line));
    let status = record.text("status");
    if !matches!(status, "approved" | "running") {
        return found;
    }
    for need in ["based-on-assessment", "process-owned-by", "automates"] {
        if !has(records, record, need) {
            found.push(format!("is {status} but has no {need} link"));
        }
    }
    if record.list("test_cases").is_empty() {
        found.push(format!("is {status} but has no test cases"));
    }
    found
}
