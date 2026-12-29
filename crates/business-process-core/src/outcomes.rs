//! The tests of a split's outcomes: what a program compares to choose one.

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::shown;

/// What is wrong with the tests of a split.
///
/// The ontology says which shape a test has and which values an operator takes, so an input or a
/// value of the wrong shape is passed over here.
pub(crate) fn wrong_tests(records: &Records, split: &Record) -> Vec<String> {
    let outputs = work_outputs(records, split);
    let outcomes = split.list("outcomes").iter();
    let lines = |outcome: &Value| {
        let label = shown(&outcome["label"]);
        let found = wrong_test(&outcome["test"], &outputs).into_iter();
        found.map(move |line| format!("outcome {label} {line}"))
    };
    outcomes.flat_map(lines).collect()
}

/// The work outputs of the activities in the processes that `element` is in.
fn work_outputs<'a>(records: &'a Records, element: &Record) -> Vec<&'a Value> {
    let definitions = records.iter().filter(|r| r.kind() == "process-definition");
    let parts = definitions.map(|d| records.targets(d, "has-element"));
    let around = parts.filter(|parts| parts.iter().any(|p| p.path == element.path));
    let activities = around.flatten().filter(|p| p.kind() == "process-activity");
    activities.flat_map(|a| a.list("work_outputs")).collect()
}

fn wrong_test(test: &Value, outputs: &[&Value]) -> Vec<String> {
    let input = test["input"].as_str().unwrap_or_default();
    if input.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let named: Vec<_> = (outputs.iter())
        .filter(|o| o["label"].as_str() == Some(input))
        .collect();
    if named.is_empty() {
        found.push(format!(
            "tests {input}, which is no work output of the process"
        ));
    }
    let value = &test["value"];
    let values = value
        .as_array()
        .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
    // One output that states no allowed values can be anything
    let allowed: Option<Vec<_>> = named
        .iter()
        .map(|o| o["allowed_values"].as_array())
        .collect();
    if let Some(allowed) = allowed.filter(|a| !a.is_empty()) {
        for one in values {
            let value = shown(one);
            if one.is_number() || one.is_boolean() {
                found.push(format!(
                    "tests for {value}, but the allowed values of {input} are texts"
                ));
            } else if one.is_string() && !allowed.iter().any(|a| a.contains(one)) {
                found.push(format!("tests for {value}, which {input} cannot be"));
            }
        }
    }
    if let ("between", [low, high]) = (test["operator"].as_str().unwrap_or_default(), values)
        && is_above(low, high)
    {
        let (low, high) = (shown(low), shown(high));
        found.push(format!(
            "tests between {low} and {high}, which holds nothing"
        ));
    }
    found
}

/// Whether one number or date is above another. A date is a text that sorts by time.
fn is_above(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(one), Value::Number(other)) => one.as_f64() > other.as_f64(),
        (Value::String(one), Value::String(other)) => one > other,
        _ => false,
    }
}
