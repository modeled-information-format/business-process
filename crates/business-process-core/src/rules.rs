//! The rules that need the whole set of records.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::evidence::evidence;
use crate::outcomes::{Around, empty_range, wrong_tests};
use crate::records::Record;
use crate::runs::{run, shared_log_names};
use crate::{Flow, Gateway, Records, Step, check_splits};

const FLOW: [&str; 3] = ["process-activity", "decision-point", "process-event"];

/// Every problem in the records as a process, each with the file it is in.
pub fn check_processes(records: &Records) -> Vec<String> {
    let mut found = records.entity_problems().to_vec();
    found.extend(identifiers(records));
    let around = Around::new(records);
    for record in records.iter() {
        let lines = match record.kind() {
            "process-definition" => definition(records, record, &around.handlers),
            "decision-point" => split(records, record, &around),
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

pub(crate) fn has(records: &Records, record: &Record, link: &str) -> bool {
    !records.targets(record, link).is_empty()
}

/// A value as a person would write it.
pub(crate) fn shown(value: &Value) -> String {
    match value {
        Value::Null => "nothing".to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn definition<'a>(records: &'a Records, record: &Record, handlers: &Handlers<'a>) -> Vec<String> {
    let mut found = shared_log_names(records, record);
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
    let reached = reachable(records, &starts, handlers);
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
    found.extend(check_splits(&flow_of(records, &reached, handlers)));
    found
}

/// The activities that handle the exceptions of each step, by the file of the step.
pub(crate) type Handlers<'a> = BTreeMap<&'a str, Vec<&'a Record>>;

pub(crate) fn handlers(records: &Records) -> Handlers<'_> {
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
pub(crate) fn comparable(name: &str) -> String {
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

fn split(records: &Records, record: &Record, around: &Around<'_>) -> Vec<String> {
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
    found.extend(wrong_tests(records, record, around));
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
    found.extend(exact_actions(record));
    found.extend(unclear_results(records, record));
    if let Some(definition) = records.by_id(source) {
        let parts = records.targets(definition, "has-element");
        let work = records.targets(record, "automates").into_iter();
        let work = work.filter(|one| !parts.iter().any(|part| part.path == one.path));
        found.extend(
            work.map(|one| format!("automates {}, which is no element of {source}", one.name())),
        );
    }
    let status = record.text("status");
    if !matches!(status, "approved" | "running") {
        return found;
    }
    for need in ["based-on-assessment", "process-owned-by", "automates"] {
        if !has(records, record, need) {
            found.push(format!("is {status} but has no {need} link"));
        }
    }
    if has(records, record, "based-on-assessment") {
        let line = |id| format!("is {status} but no assessment that it is based on is of {id}");
        found.extend(not_assessed(records, record).into_iter().map(line));
    }
    if record.list("test_cases").is_empty() {
        found.push(format!("is {status} but has no test cases"));
    }
    found.extend(unfinished(record).map(|lack| format!("is {status} but {lack}")));
    found
}

/// Where the exact form of the actions of an automation contradicts itself or the text for people.
/// Whether an operation with this rule changes anything. One that does not say it counts as a change.
pub(crate) fn changes(rule: &Value) -> bool {
    !matches!(rule["effect"].as_str(), Some("none" | "read"))
}

/// Whether an operation with this rule makes a change that counts, and not only a draft.
pub(crate) fn commits(rule: &Value) -> bool {
    changes(rule) && rule["effect"].as_str() != Some("draft")
}

/// What the work of an automation gives, with the values that the process allows. The result of a
/// decision has the name of the decision, and its values are the labels of the outcomes.
pub(crate) fn results(records: &Records, sheet: &Record) -> Vec<(String, Option<Vec<Value>>)> {
    let mut found = Vec::new();
    for work in records.targets(sheet, "automates") {
        if work.text("direction") == "split" {
            let labels = work.list("outcomes").iter();
            let labels = labels.map(|one| one["label"].clone()).collect();
            found.push((work.text("name").to_owned(), Some(labels)));
        }
        for output in work.list("work_outputs") {
            let allowed = output["allowed_values"].as_array().cloned();
            found.push((shown(&output["label"]), allowed));
        }
    }
    found
}

/// The results that two pieces of the automated work give with other values, so that nobody can tell
/// which ones a step may use.
fn unclear_results(records: &Records, sheet: &Record) -> BTreeSet<String> {
    let mut values: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
    let mut found = BTreeSet::new();
    for (label, allowed) in results(records, sheet) {
        let allowed = allowed.map(|all| all.iter().map(shown).collect());
        if values.get(&label).is_some_and(|before| *before != allowed) {
            found.insert(format!(
                "automates work that gives {label} with different allowed values"
            ));
        }
        values.entry(label).or_insert(allowed);
    }
    found
}

/// The automated work that no assessment behind the automation is of.
pub(crate) fn not_assessed(records: &Records, sheet: &Record) -> Vec<String> {
    let assessments = records.targets(sheet, "based-on-assessment").into_iter();
    let assessed: Vec<&Record> = assessments
        .flat_map(|one| records.targets(one, "assesses"))
        .collect();
    let work = records.targets(sheet, "automates").into_iter();
    let work = work.filter(|one| !assessed.iter().any(|other| other.path == one.path));
    work.map(|one| one.name().to_owned()).collect()
}

/// Where the exact form of the actions of an automation contradicts itself or the text for people.
fn exact_actions(record: &Record) -> Vec<String> {
    let limit = &record.entity()["approval"]["threshold_test"];
    let limit = empty_range(limit).map(|line| format!("the threshold_test tests {line}"));
    let mut found: Vec<String> = limit.into_iter().collect();
    for rule in record.list("stop_rules") {
        let line = empty_range(&rule["test"]);
        found.extend(
            line.map(|line| format!("the stop rule {} tests {line}", shown(&rule["label"]))),
        );
    }
    for rule in record.list("tool_rules") {
        let list = match rule["rule"].as_str() {
            Some("permit") => "permitted_actions",
            Some("forbid") => "forbidden_actions",
            _ => continue,
        };
        if !record.list(list).contains(&rule["action"]) {
            let action = shown(&rule["action"]);
            found.push(format!(
                "has a tool rule for {action}, which is not in {list}"
            ));
        }
    }
    for (number, one) in record.list("tool_rules").iter().enumerate() {
        let is_same = |other: &&Value| {
            other["rule"].as_str() == Some("permit")
                && other["tool"] == one["tool"]
                && other["operation"] == one["operation"]
        };
        let mut before = record
            .list("tool_rules")
            .iter()
            .take(number)
            .filter(is_same);
        let differs = |other: &Value| other["effect"] != one["effect"];
        if one["rule"].as_str() == Some("permit") && before.any(differs) {
            found.push(format!(
                "has two rules for {} in {} with different effects",
                shown(&one["operation"]),
                shown(&one["tool"])
            ));
        }
    }
    let keys = record.list("duplicate_key");
    for step in record.list("workflow_steps") {
        let rules = record.list("tool_rules").iter();
        let rules = rules
            .filter(|one| one["tool"] == step["tool"] && one["operation"] == step["operation"]);
        let rules: Vec<&Value> = rules.collect();
        let is = |rule: &str| rules.iter().any(|one| one["rule"].as_str() == Some(rule));
        let name = format!("{} in {}", shown(&step["operation"]), shown(&step["tool"]));
        if is("forbid") || !is("permit") {
            found.push(format!(
                "has the step {name}, which its tool rules do not permit"
            ));
        }
        let commits = rules
            .iter()
            .any(|one| one["rule"].as_str() == Some("permit") && commits(one));
        let inputs = step["inputs"].as_array().map_or(&[][..], Vec::as_slice);
        let missing = keys.iter().filter(|key| commits && !inputs.contains(key));
        found.extend(missing.map(|key| {
            format!(
                "the step {name} commits, but {} of the duplicate_key is none of its inputs",
                shown(key)
            )
        }));
    }
    found
}

/// What an automation still lacks before code can control it.
fn unfinished(record: &Record) -> impl Iterator<Item = String> {
    let mut found = Vec::new();
    for (list, rule) in [
        ("permitted_actions", "permit"),
        ("forbidden_actions", "forbid"),
    ] {
        for action in record.list(list) {
            let mut rules = record.list("tool_rules").iter();
            if !rules.any(|one| &one["action"] == action && one["rule"].as_str() == Some(rule)) {
                found.push(format!("has no tool rule to {rule} {}", shown(action)));
            }
        }
    }
    let mut rules = record.list("tool_rules").iter();
    if rules.any(|one| one["rule"].as_str() == Some("permit") && one["effect"].is_null()) {
        found.push("has a tool rule that permits without an effect".to_owned());
    }
    if record.list("workflow_steps").is_empty() {
        found.push("has no workflow_steps".to_owned());
    }
    let approval = &record.entity()["approval"];
    let needed = approval["needed"].as_str().unwrap_or_default();
    if needed != "none" && shown(&approval["approver_role"]) == "nothing" {
        found.push("does not say which role approves".to_owned());
    }
    if needed == "above-threshold" && approval["threshold_test"].is_null() {
        found.push("has no threshold_test".to_owned());
    }
    found.into_iter()
}
