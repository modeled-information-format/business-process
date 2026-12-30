//! The tests of a split's outcomes: what a program compares to choose one.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::records::Record;
use crate::rules::{Handlers, handlers, shown};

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
pub(crate) fn wrong_tests(records: &Records, split: &Record, around: &Around<'_>) -> Vec<String> {
    let mut found = equal_tests(split);
    let processes = inputs(records, split, around);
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
pub(crate) fn meaning(test: &Value) -> Option<(String, String, bool, Vec<String>)> {
    let written = |part: &str| test[part].as_str().filter(|text| !text.is_empty());
    let (input, operator) = (written("input")?.to_owned(), written("operator")?);
    let plain = |value: &Value| whole(value).unwrap_or_else(|| value.to_string());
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
    Some((input, operator.to_owned(), value.is_array(), values))
}

/// A number such as 1.0 or 1e16 with the digits of the whole number that it is. Whole numbers stay
/// as they are written, because a decimal number cannot tell two neighbours above 2^53 apart.
pub(crate) fn whole(value: &Value) -> Option<String> {
    let number = value.as_f64().filter(|_| value.is_f64())?;
    (number.fract() == 0.0).then(|| format!("{:.0}", number + 0.0)) // 0.0 makes -0.0 the same as 0
}

/// What the split can test, for each process that it is in.
fn inputs<'a>(records: &'a Records, split: &Record, around: &Around<'a>) -> Vec<Inputs<'a>> {
    let before = around.before(split);
    let processes = around.processes.get(split.path.as_str());
    let processes = processes.map_or(&[][..], Vec::as_slice);
    let mut found = Vec::new();
    for process in processes {
        let parts = records.targets(process, "has-element");
        let ordered = matches!(process.text("flow_style"), "" | "ordered");
        let gives = |p: &Record| {
            p.kind() == "process-activity" && (!ordered || before.contains(p.path.as_str()))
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

/// What stands around each step. Making it goes through every record, so it is made once for a set
/// and not for each step.
pub(crate) struct Around<'a> {
    pub(crate) handlers: Handlers<'a>,
    /// The files of the steps that lead straight to a step, by its file.
    ways: BTreeMap<&'a str, Vec<&'a str>>,
    /// The processes that a record is an element of, by its file, in the order of the set.
    processes: BTreeMap<&'a str, Vec<&'a Record>>,
}

impl<'a> Around<'a> {
    pub(crate) fn new(records: &'a Records) -> Self {
        let handlers = handlers(records);
        let mut ways: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut processes: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
        for from in records.iter() {
            let handled = handlers.get(from.path.as_str()).into_iter().flatten();
            let next = records.targets(from, "followed-by").into_iter();
            for to in next.chain(handled.copied()) {
                ways.entry(&to.path).or_default().push(&from.path);
            }
        }
        for process in records.iter().filter(|r| r.kind() == "process-definition") {
            let parts = records.targets(process, "has-element").into_iter();
            // A process that names an element twice is still one
            let parts: BTreeSet<&str> = parts.map(|part| part.path.as_str()).collect();
            for part in parts {
                processes.entry(part).or_default().push(process);
            }
        }
        Self {
            handlers,
            ways,
            processes,
        }
    }

    /// The files of the steps from which the flow leads to `step`, also by way of a loop.
    pub(crate) fn before(&self, step: &Record) -> BTreeSet<&'a str> {
        let leading = |to: &str| self.ways.get(to).into_iter().flatten().copied();
        let mut seen = BTreeSet::new();
        let mut todo: Vec<&str> = leading(&step.path).collect();
        while let Some(here) = todo.pop() {
            if seen.insert(here) {
                todo.extend(leading(here));
            }
        }
        seen
    }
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
    // Several steps may give it, on two branches or in a loop, so every value of each is allowed.
    // Which of them ran last is not worked out here.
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

/// A date, written as 2026-12-29. Dates in this form sort by time.
pub(crate) fn date(value: &Value) -> Option<&str> {
    let text = value.as_str()?;
    let number = |from, to| {
        let digits = text.get(from..to)?;
        let all = digits.bytes().all(|byte| byte.is_ascii_digit());
        digits.parse::<u32>().ok().filter(|_| all)
    };
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    let form = text.len() == 10 && text.get(4..5) == Some("-") && text.get(7..8) == Some("-");
    (form && year > 0 && (1..=days).contains(&day)).then_some(text)
}

/// Whether two values are the same: numbers by their value, whether or not they are written with a
/// point, and lists and objects by their parts.
pub(crate) fn same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(a), Value::Number(b)) if a.is_f64() || b.is_f64() => {
            let numbers = a.as_f64().zip(b.as_f64());
            numbers.is_some_and(|(a, b)| a.partial_cmp(&b) == Some(Ordering::Equal))
        },
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        },
        (Value::Object(a), Value::Object(b)) => {
            let has = |(name, a): (&String, &Value)| b.get(name).is_some_and(|b| same(a, b));
            a.len() == b.len() && a.iter().all(has)
        },
        _ => one == other,
    }
}

/// Whether a value meets a test. Nothing where the two cannot be compared.
pub(crate) fn meets(test: &Value, value: &Value) -> Option<bool> {
    let limit = &test["value"];
    let order = |limit: &Value| match (value, limit) {
        (Value::Number(one), Value::Number(other)) => one.as_f64()?.partial_cmp(&other.as_f64()?),
        _ => Some(date(value)?.cmp(date(limit)?)),
    };
    let is_same = |one: &Value| {
        let is_kind = std::mem::discriminant(one) == std::mem::discriminant(value);
        let numbers = one.as_f64().zip(value.as_f64());
        is_kind.then(|| {
            numbers.map_or_else(
                || one == value,
                |(one, other)| one.total_cmp(&other).is_eq(),
            )
        })
    };
    match test["operator"].as_str()? {
        "equal" => is_same(limit),
        "not-equal" => is_same(limit).map(|same| !same),
        "less" => order(limit).map(Ordering::is_lt),
        "greater" => order(limit).map(Ordering::is_gt),
        "between" => {
            let [low, high] = limit.as_array()?.as_slice() else {
                return None;
            };
            Some(order(low)?.is_ge() && order(high)?.is_le())
        },
        "one-of" => {
            let all: Option<Vec<bool>> = limit.as_array()?.iter().map(is_same).collect();
            Some(all?.contains(&true))
        },
        _ => None,
    }
}

/// A range whose ends are the wrong way round.
pub(crate) fn empty_range(test: &Value) -> Option<String> {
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
