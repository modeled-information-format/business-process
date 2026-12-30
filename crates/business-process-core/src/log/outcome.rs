//! Which outcome of a split a logged value stands for.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::flow::Flow;
use super::{Event, LogError};
use crate::Records;
use crate::outcomes::{Around, date};
use crate::records::Record;

/// A split whose outcomes are counted, and the steps whose events show them.
pub(super) struct Decision<'a> {
    pub(super) split: &'a Record,
    /// The names of the activities whose events hold the value.
    activities: Vec<&'a str>,
    /// The flow around the split.
    pub(super) flow: Flow<'a>,
    /// For each of these names, the values that the records allow, if they name them.
    allowed: BTreeMap<&'a str, Vec<&'a Value>>,
}

/// What a value of an event stands for.
pub(super) enum Meaning<'a> {
    /// This outcome.
    Outcome(&'a str),
    /// The default outcome. No test names the value, and the records do not say which are allowed.
    Rest(&'a str),
    /// Nothing, because the records name the allowed values, and this is none of them.
    NotAllowed,
    /// No single outcome.
    Unclear,
}

impl<'a> Decision<'a> {
    /// The split with this `entity_id` among the parts of a process.
    ///
    /// Without tests, its outcome shows in the activities that lead straight to it. With tests,
    /// it shows in those that give the tested value.
    pub(super) fn find(
        records: &'a Records,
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
        if same_labels(split.list("outcomes")) {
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
                let leads = Around::new(records).before(split);
                (sources.into_iter())
                    .filter(|g| leads.contains(g.path.as_str()))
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
        let activities: Vec<&str> = shows.iter().flat_map(|p| p.log_names()).collect();
        let is_another = |p: &&Record| p.kind() == "process-activity" && !is_shown(&p.path);
        let mut others = parts
            .iter()
            .filter(|p| is_another(p))
            .flat_map(|p| p.log_names());
        if others.any(|name| activities.contains(&name)) {
            return Err(stopped(
                "another activity of the process has the same name as one that shows it",
            ));
        }
        Ok(Self {
            split,
            activities,
            flow: Flow::new(records, parts, split, is_ordered),
            allowed: inputs
                .first()
                .map_or_else(BTreeMap::new, |input| allowed(&shows, input)),
        })
    }

    /// Whether an event is one of those that hold the value.
    pub(super) fn is_shown_by(&self, event: &Event) -> bool {
        self.activities.contains(&event.activity.as_str())
    }

    /// The labels of the outcomes, in the order of the record.
    pub(super) fn labels(&self) -> impl Iterator<Item = &'a str> {
        (self.split.list("outcomes").iter()).filter_map(|o| o["label"].as_str())
    }

    /// What the value of an event of this activity stands for. An outcome with a test is taken
    /// when the test holds, and one without a test when the value is its label, whatever the
    /// capitals. The default outcome is taken when every other one has a test that the value
    /// can be compared with, and none holds.
    pub(super) fn meaning(&self, activity: &str, value: &str) -> Meaning<'a> {
        let allowed = self.allowed.get(activity);
        if allowed.is_some_and(|all| !all.iter().any(|one| same(one, value) == Some(true))) {
            return Meaning::NotAllowed;
        }
        match self.outcome(value) {
            Some((label, true)) if allowed.is_none() => Meaning::Rest(label),
            Some((label, _)) => Meaning::Outcome(label),
            None => Meaning::Unclear,
        }
    }

    /// The label of the one outcome that a value stands for, and whether only the default is left.
    fn outcome(&self, value: &str) -> Option<(&'a str, bool)> {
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
            [one] => Some((one, false)),
            [] if tested && compared => {
                let rest = outcomes.iter().find(|o| is_default(o))?;
                Some((rest["label"].as_str()?, true))
            },
            _ => None,
        }
    }
}

/// The values that the records allow for a work output, by the name of the activity that gives it.
/// A name is left out if one of its activities allows any value.
fn allowed<'a>(shows: &[&'a Record], input: &str) -> BTreeMap<&'a str, Vec<&'a Value>> {
    let (mut allowed, mut free) = (BTreeMap::<&str, Vec<&Value>>::new(), BTreeSet::new());
    for step in shows {
        let outputs = step.list("work_outputs").iter();
        let outputs = outputs.filter(|o| o["label"].as_str() == Some(input));
        let lists: Vec<&[Value]> = outputs
            .map(|o| {
                o["allowed_values"]
                    .as_array()
                    .map_or(&[][..], Vec::as_slice)
            })
            .collect();
        for name in step.log_names() {
            allowed
                .entry(name)
                .or_default()
                .extend(lists.iter().copied().flatten());
            free.extend(lists.iter().any(|list| list.is_empty()).then_some(name));
        }
    }
    allowed.retain(|name, _| !free.contains(name));
    allowed
}

/// Whether two outcomes have one label. A logged value is compared with the label of an outcome
/// without a test whatever its capitals, so there they do not make two labels different.
fn same_labels(outcomes: &[Value]) -> bool {
    let labels = || outcomes.iter().enumerate();
    labels().any(|(place, one)| {
        labels().take(place).any(|(_, other)| {
            let (Some(a), Some(b)) = (one["label"].as_str(), other["label"].as_str()) else {
                return false;
            };
            let have_tests = one["test"].is_object() && other["test"].is_object();
            a == b || (!have_tests && plain(a) == plain(b))
        })
    })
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
            let all: Vec<Option<bool>> = limits.iter().map(|one| same(one, logged)).collect();
            if all.contains(&Some(true)) {
                Some(true)
            } else {
                (!all.contains(&None)).then_some(false)
            }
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
        let logged = logged.trim().parse::<f64>().ok();
        // The words inf and nan are no numbers here
        return logged.filter(|n| n.is_finite())?.partial_cmp(&limit);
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
