//! The tests of a split's outcomes: what a program compares to choose one.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::{handlers, shown};

/// The work outputs that a split can test in one process that it is in.
struct Inputs<'a> {
    /// The work outputs of each step that can give one.
    outputs: Vec<&'a [Value]>,
    /// Which steps these are: any, or the earlier ones where the process has an order.
    steps: String,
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
        let Some(meaning) = meaning(&outcome["test"]) else {
            continue;
        };
        if let Some(other) = first.get(&meaning) {
            found.push(format!("outcomes {other} and {label} have the same test"));
        } else {
            first.insert(meaning, label);
        }
    }
    found
}

/// What a test compares, in a form that is equal for tests that mean the same: 1 is 1.0, and the
/// order of a `one-of` list does not count. Nothing for a test with a part missing.
fn meaning(test: &Value) -> Option<(String, String, bool, Vec<String>)> {
    let operator = test["operator"].as_str()?;
    let plain = |value: &Value| {
        // Adding 0.0 makes -0.0 the same as 0
        let number = value.as_f64().map(|number| (number + 0.0).to_string());
        number.unwrap_or_else(|| value.to_string())
    };
    let value = &test["value"];
    let mut values: Vec<String> = match value {
        Value::Null => return None,
        Value::Array(values) => values.iter().map(plain).collect(),
        one => vec![plain(one)],
    };
    if operator == "one-of" {
        values.sort();
        values.dedup();
    }
    let input = test["input"].as_str()?.to_owned();
    Some((input, operator.to_owned(), value.is_array(), values))
}

/// What the split can test, for each process that it is in.
fn inputs<'a>(records: &'a Records, split: &Record) -> Vec<Inputs<'a>> {
    let ways = Ways::new(records);
    let split = split.path.as_str();
    let before = walk(&ways.back, ways.back.get(split).cloned(), split);
    let has_split = |p: &&Record| {
        let parts = records.targets(p, "has-element");
        p.kind() == "process-definition" && parts.iter().any(|p| p.path == split)
    };
    let processes: Vec<&Record> = records.iter().filter(has_split).collect();
    let mut found = Vec::new();
    for process in &processes {
        let parts = records.targets(process, "has-element");
        let ordered = matches!(process.text("flow_style"), "" | "ordered");
        let starts = parts
            .iter()
            .filter(|p| p.kind() == "process-event" && p.text("event_position") == "start");
        let starts: Vec<&str> = starts.map(|p| p.path.as_str()).collect();
        // A step that the flow reaches only through the split has given nothing the first time.
        // Without a start event nobody can tell, and that is reported by itself.
        let first = (!starts.is_empty()).then(|| walk(&ways.on, Some(starts), split));
        let gives = |p: &Record| {
            let path = p.path.as_str();
            let earlier = before.contains(path) && first.as_ref().is_none_or(|f| f.contains(path));
            p.kind() == "process-activity" && (!ordered || earlier)
        };
        // An element that the process names twice is still one
        let steps: BTreeMap<&str, &Record> = (parts.iter().filter(|p| gives(p)))
            .map(|p| (p.path.as_str(), *p))
            .collect();
        let kind = if ordered { "earlier step" } else { "step" };
        let mut steps_named = format!("{kind} of the process");
        if processes.len() > 1 {
            steps_named = format!("{steps_named} {}", process.name());
        }
        found.push(Inputs {
            outputs: steps.values().map(|a| a.list("work_outputs")).collect(),
            steps: steps_named,
        });
    }
    if found.is_empty() {
        found.push(Inputs {
            outputs: Vec::new(),
            steps: "step of the process".to_owned(),
        });
    }
    found
}

/// The steps next to each step, by file: those that it leads to, and those that lead to it.
struct Ways<'a> {
    on: BTreeMap<&'a str, Vec<&'a str>>,
    back: BTreeMap<&'a str, Vec<&'a str>>,
}

impl<'a> Ways<'a> {
    fn new(records: &'a Records) -> Self {
        let handlers = handlers(records);
        let mut ways = Self {
            on: BTreeMap::new(),
            back: BTreeMap::new(),
        };
        for from in records.iter() {
            let from_path = from.path.as_str();
            let handled = handlers.get(from_path).into_iter().flatten().copied();
            for to in (records.targets(from, "followed-by").into_iter()).chain(handled) {
                ways.on.entry(from_path).or_default().push(&to.path);
                ways.back.entry(&to.path).or_default().push(from_path);
            }
        }
        ways
    }
}

/// The steps on the ways from these ones, without going through `stop`.
fn walk<'a>(
    ways: &BTreeMap<&'a str, Vec<&'a str>>,
    from: Option<Vec<&'a str>>,
    stop: &str,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut todo = from.unwrap_or_default();
    while let Some(here) = todo.pop() {
        if here != stop && seen.insert(here) {
            todo.extend(ways.get(here).into_iter().flatten());
        }
    }
    seen
}

fn wrong_input(name: &str, test: &Value, process: &Inputs<'_>) -> Vec<String> {
    let is_named = |o: &&Value| o["label"].as_str() == Some(name);
    let of_steps = process.outputs.iter();
    let named: Vec<Vec<&Value>> = of_steps
        .map(|outputs| outputs.iter().filter(is_named).collect())
        .collect();
    if named.iter().any(|of_step| of_step.len() > 1) {
        return vec![format!("{name}, which one step gives more than once")];
    }
    // Several steps may give it, on two branches or one after the other. The last one counts.
    let named = named.concat();
    if named.is_empty() {
        return vec![format!("{name}, which no {} gives", process.steps)];
    }
    let lists: Option<Vec<&Vec<Value>>> =
        (named.iter().map(|o| o["allowed_values"].as_array())).collect();
    let Some(lists) = lists else {
        return Vec::new();
    };
    let allowed: Vec<&Value> = lists.into_iter().flatten().collect();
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
        } else if one.is_string() && !is_limit && !allowed.contains(&one) {
            found.push(format!("for {value}, which {name} cannot be"));
        }
    }
    found.extend(unmet(name, test, &allowed));
    found
}

/// A comparison with dates that no allowed value can meet, so the outcome is never chosen.
fn unmet(name: &str, test: &Value, allowed: &[&Value]) -> Option<String> {
    let value = &test["value"];
    let mut dates = allowed.iter().filter_map(|one| date(one));
    let (met, limit) = match test["operator"].as_str()? {
        "less" => {
            let limit = date(value)?;
            (dates.any(|d| d < limit), format!("less than {limit}"))
        },
        "greater" => {
            let limit = date(value)?;
            (dates.any(|d| d > limit), format!("greater than {limit}"))
        },
        "between" => {
            let [low, high] = value.as_array()?.as_slice() else {
                return None;
            };
            let (low, high) = (date(low)?, date(high)?);
            // An empty range is reported by itself
            let met = low > high || dates.any(|d| low <= d && d <= high);
            (met, format!("between {low} and {high}"))
        },
        _ => return None,
    };
    (!met).then(|| format!("{limit}, which no allowed value of {name} meets"))
}

/// A text of the form 2026-12-29, which is always a date. Dates sort by time.
fn date(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| {
        text.len() == 10
            && (text.bytes().enumerate()).all(|(at, byte)| match at {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            })
    })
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
