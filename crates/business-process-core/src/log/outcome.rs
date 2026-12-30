//! Which outcome of a split a logged value stands for.

use serde_json::Value;

use super::LogError;
use crate::Records;
use crate::outcomes::{before, date};
use crate::records::Record;

/// A split whose outcomes are counted, and the steps whose events show them.
pub(super) struct Decision<'a> {
    pub(super) split: &'a Record,
    /// The names of the activities whose events hold the value.
    pub(super) activities: Vec<&'a str>,
    /// Whether one of these can happen again before the split is reached.
    pub(super) can_repeat: bool,
}

impl<'a> Decision<'a> {
    /// The split with this `entity_id` among the parts of a process.
    ///
    /// Without tests, its outcome shows in the activities that lead straight to it. With tests,
    /// it shows in those that give the tested value, if no other such one has to follow first.
    pub(super) fn find(
        records: &Records,
        process: &Record,
        parts: &[&'a Record],
        id: &str,
    ) -> Result<Self, LogError> {
        let stopped = |reason| LogError::Decision {
            id: id.to_owned(),
            reason,
        };
        let is_ordered = matches!(process.text("flow_style"), "" | "ordered");
        let split = (parts.iter().copied())
            .find(|p| p.kind() == "decision-point" && p.id() == id)
            .ok_or_else(|| stopped("the process has no such decision point"))?;
        if split.text("gateway_kind") != "exclusive" || split.text("direction") != "split" {
            return Err(stopped("it is not an exclusive split"));
        }
        let label = |o: &Value| o["label"].as_str().map(plain);
        let labels: Vec<Option<String>> = split.list("outcomes").iter().map(label).collect();
        if (1..labels.len()).any(|n| labels[..n].contains(&labels[n])) {
            return Err(stopped("two of its outcomes have the same label"));
        }
        let mut inputs: Vec<&str> = (split.list("outcomes").iter())
            .filter_map(|o| o["test"]["input"].as_str())
            .collect();
        inputs.sort_unstable();
        inputs.dedup();
        if inputs.len() > 1 {
            return Err(stopped("its tests compare more than one input"));
        }
        let steps = (parts.iter().copied()).filter(|p| p.kind() == "process-activity");
        let shows: Vec<&Record> = if let Some(input) = inputs.first() {
            let gives = |step: &&Record| {
                (step.list("work_outputs").iter()).any(|o| o["label"].as_str() == Some(input))
            };
            let sources: Vec<&Record> = steps.filter(gives).collect();
            if is_ordered {
                // The value given last counts, so not a step whose value another one replaces
                let gives = |path: &str| sources.iter().any(|g| g.path == path);
                let last = before(records, split, gives);
                (sources.iter().copied())
                    .filter(|g| last.contains(g.path.as_str()))
                    .collect()
            } else if sources.len() > 1 {
                return Err(stopped(
                    "several activities give the tested value, in no stated order",
                ));
            } else {
                sources
            }
        } else {
            let leads = |step: &&Record| {
                (records.targets(step, "followed-by").iter()).any(|to| to.path == split.path)
            };
            steps.filter(leads).collect()
        };
        if shows.is_empty() {
            return Err(stopped("no activity of the process shows its outcome"));
        }
        let is_shown = |path: &str| shows.iter().any(|s| s.path == path);
        // If one of them leads to another, or back to itself, without the split in between, two
        // events of a case may belong to one decision
        let ends = |path: &str| path == split.path || is_shown(path);
        let earlier = |step: &&Record| before(records, step, ends);
        let can_repeat = !is_ordered || shows.iter().flat_map(earlier).any(is_shown);
        let activities: Vec<&str> = shows.iter().map(|p| p.text("name")).collect();
        let is_another = |p: &&Record| p.kind() == "process-activity" && !is_shown(&p.path);
        if (parts.iter().filter(|p| is_another(p))).any(|p| activities.contains(&p.text("name"))) {
            return Err(stopped(
                "another activity of the process has the same name as one that shows it",
            ));
        }
        Ok(Self {
            split,
            activities,
            can_repeat,
        })
    }

    /// The labels of the outcomes, in the order of the record.
    pub(super) fn labels(&self) -> impl Iterator<Item = &'a str> {
        (self.split.list("outcomes").iter()).filter_map(|o| o["label"].as_str())
    }

    /// The label of the one outcome that the value stands for. An outcome with a test is taken
    /// when the test holds, and one without a test when the value is its label, whatever the
    /// capitals. The default outcome is taken when every other one has a test that the value
    /// can be compared with, and none holds.
    pub(super) fn outcome(&self, value: &str) -> Option<&'a str> {
        let is_default = |o: &Value| o["is_default"] == Value::Bool(true);
        let outcomes = self.split.list("outcomes");
        let mut met = Vec::new();
        let (mut tested, mut compared) = (true, true);
        for outcome in outcomes {
            let label = outcome["label"].as_str()?;
            let holds = if outcome["test"].is_object() {
                let holds = holds(&outcome["test"], value);
                compared &= holds.is_some();
                holds == Some(true)
            } else {
                tested &= is_default(outcome);
                plain(label) == plain(value)
            };
            if holds {
                met.push(label);
            }
        }
        match met.as_slice() {
            [one] => Some(one),
            [] if tested && compared => {
                (outcomes.iter().find(|o| is_default(o)))?["label"].as_str()
            },
            _ => None,
        }
    }
}

/// A label in the form in which two are compared.
fn plain(label: &str) -> String {
    label.trim().to_lowercase()
}

/// Whether a logged value meets a test. Nothing if the two cannot be compared.
fn holds(test: &Value, logged: &str) -> Option<bool> {
    let value = &test["value"];
    let limits = value.as_array().map_or(&[][..], Vec::as_slice);
    match test["operator"].as_str()? {
        "equal" => same(value, logged),
        "not-equal" => same(value, logged).map(|same| !same),
        "one-of" => {
            let all: Option<Vec<bool>> = limits.iter().map(|one| same(one, logged)).collect();
            Some(all?.contains(&true))
        },
        "less" => order(logged, value).map(std::cmp::Ordering::is_lt),
        "greater" => order(logged, value).map(std::cmp::Ordering::is_gt),
        "between" => {
            let [low, high] = limits else {
                return None;
            };
            Some(order(logged, low)?.is_ge() && order(logged, high)?.is_le())
        },
        _ => None,
    }
}

fn same(value: &Value, logged: &str) -> Option<bool> {
    match value {
        Value::String(text) => {
            let logged = if date(value).is_some() {
                day(logged)?
            } else {
                logged
            };
            Some(text == logged)
        },
        Value::Bool(value) => {
            let logged = logged.trim().to_lowercase().parse::<bool>().ok()?;
            Some(logged == *value)
        },
        Value::Number(_) => order(logged, value).map(std::cmp::Ordering::is_eq),
        _ => None,
    }
}

/// How a logged number or date compares with a limit of the same kind.
fn order(logged: &str, limit: &Value) -> Option<std::cmp::Ordering> {
    let number = limit.to_string();
    if let Some(limit) = limit.as_f64() {
        // A decimal number cannot tell two neighbours above 2^53 apart
        let whole = |text: &str| text.trim().parse::<i128>().ok();
        if let (Some(logged), Some(limit)) = (whole(logged), whole(&number)) {
            return Some(logged.cmp(&limit));
        }
        return logged.trim().parse::<f64>().ok()?.partial_cmp(&limit);
    }
    Some(day(logged)?.cmp(date(limit)?))
}

/// The date of a logged date, or of a logged date and time as it is on the clock there.
fn day(logged: &str) -> Option<&str> {
    let logged = logged.trim();
    let has_time = || {
        logged.parse::<jiff::Timestamp>().is_ok() || logged.parse::<jiff::civil::DateTime>().is_ok()
    };
    let day = logged.get(..10)?;
    let is_date = date(&Value::from(day)).is_some() && (logged.len() == 10 || has_time());
    is_date.then_some(day)
}
