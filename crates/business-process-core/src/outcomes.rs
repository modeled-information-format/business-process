//! The tests of a split's outcomes: what a program compares to choose one.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::{handlers, shown};

/// The work outputs that a split can test in one process that it is in.
struct Inputs<'a> {
    outputs: Vec<&'a Value>,
    /// Which steps can give an output: any, or the earlier ones where the process has an order.
    steps: &'static str,
}

/// What is wrong with the tests of a split.
///
/// The ontology says which shape a test has and which values an operator takes, so an input or a
/// value of the wrong shape is passed over here.
pub(crate) fn wrong_tests(records: &Records, split: &Record) -> Vec<String> {
    let mut found = equal_tests(split);
    let processes = inputs(records, split);
    for outcome in split.list("outcomes") {
        let test = &outcome["test"];
        let name = test["input"].as_str().unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let wrong = processes.iter().flat_map(|p| wrong_input(name, test, p));
        for line in wrong.chain(empty_range(test)) {
            let line = format!("outcome {} tests {line}", shown(&outcome["label"]));
            if !found.contains(&line) {
                found.push(line);
            }
        }
    }
    found
}

/// Outcomes that a program cannot choose between, where only one may be taken.
fn equal_tests(split: &Record) -> Vec<String> {
    if split.text("gateway_kind") != "exclusive" {
        return Vec::new();
    }
    let mut first = BTreeMap::new();
    let mut found = Vec::new();
    for outcome in split
        .list("outcomes")
        .iter()
        .filter(|o| o["test"].is_object())
    {
        let label = shown(&outcome["label"]);
        let parts = ["input", "operator", "value"].map(|part| outcome["test"][part].to_string());
        if let Some(other) = first.get(&parts) {
            found.push(format!("outcomes {other} and {label} have the same test"));
        } else {
            first.insert(parts, label);
        }
    }
    found
}

/// What the split can test, for each process that it is in.
fn inputs<'a>(records: &'a Records, split: &Record) -> Vec<Inputs<'a>> {
    let before = before(records, split);
    let mut found = Vec::new();
    for process in records.iter().filter(|r| r.kind() == "process-definition") {
        let parts = records.targets(process, "has-element");
        if !parts.iter().any(|p| p.path == split.path) {
            continue;
        }
        let ordered = matches!(process.text("flow_style"), "" | "ordered");
        let gives = |p: &Record| {
            p.kind() == "process-activity" && (!ordered || before.contains(p.path.as_str()))
        };
        // An element that the process names twice is still one
        let steps: BTreeMap<&str, &Record> = (parts.into_iter().filter(|p| gives(p)))
            .map(|p| (p.path.as_str(), p))
            .collect();
        found.push(Inputs {
            outputs: steps
                .values()
                .flat_map(|a| a.list("work_outputs"))
                .collect(),
            steps: if ordered { "earlier step" } else { "step" },
        });
    }
    if found.is_empty() {
        found.push(Inputs {
            outputs: Vec::new(),
            steps: "step",
        });
    }
    found
}

/// The files of the steps from which the flow leads to `step`.
fn before<'a>(records: &'a Records, step: &Record) -> BTreeSet<&'a str> {
    let handlers = handlers(records);
    let mut ways: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for from in records.iter() {
        let next = records.targets(from, "followed-by").into_iter();
        for to in next.chain(
            handlers
                .get(from.path.as_str())
                .into_iter()
                .flatten()
                .copied(),
        ) {
            ways.entry(&to.path).or_default().push(&from.path);
        }
    }
    let mut seen = BTreeSet::new();
    let mut todo = ways.get(step.path.as_str()).cloned().unwrap_or_default();
    while let Some(here) = todo.pop() {
        if seen.insert(here) {
            todo.extend(ways.get(here).into_iter().flatten());
        }
    }
    seen
}

fn wrong_input(name: &str, test: &Value, process: &Inputs<'_>) -> Vec<String> {
    let named = |o: &&&Value| o["label"].as_str() == Some(name);
    let named: Vec<&&Value> = process.outputs.iter().filter(named).collect();
    let output = match named.as_slice() {
        [] => {
            return vec![format!(
                "{name}, which no {} of the process gives",
                process.steps
            )];
        },
        [one] => one,
        _ => return vec![format!("{name}, which more than one work output is called")],
    };
    let Some(allowed) = output["allowed_values"].as_array() else {
        return Vec::new();
    };
    // The limit of a comparison only has to lie between the values, so it need not be one of them
    let is_limit = matches!(
        test["operator"].as_str(),
        Some("less" | "greater" | "between")
    );
    let value = &test["value"];
    let values = value
        .as_array()
        .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
    let mut found = Vec::new();
    for one in values {
        let value = shown(one);
        if one.is_number() || one.is_boolean() {
            found.push(format!(
                "for {value}, but the allowed values of {name} are texts"
            ));
        } else if one.is_string() && !is_limit && !allowed.contains(one) {
            found.push(format!("for {value}, which {name} cannot be"));
        }
    }
    found
}

fn empty_range(test: &Value) -> Option<String> {
    let [low, high] = test["value"].as_array()?.as_slice() else {
        return None;
    };
    let empty = test["operator"].as_str() == Some("between") && is_above(low, high);
    empty.then(|| {
        format!(
            "between {} and {}, which holds nothing",
            shown(low),
            shown(high)
        )
    })
}

/// Whether one number or date is above another. A date is a text that sorts by time.
fn is_above(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(one), Value::Number(other)) => one.as_f64() > other.as_f64(),
        (Value::String(one), Value::String(other)) => one > other,
        _ => false,
    }
}
