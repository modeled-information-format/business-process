//! Which outcome of a split a logged value stands for.

use serde_json::Value;

use super::LogError;
use crate::Records;
use crate::outcomes::date;
use crate::records::Record;

/// A split whose outcomes are counted, and the steps whose events show them.
pub(super) struct Decision<'a> {
    pub(super) split: &'a Record,
    /// The names of the activities whose events hold the value.
    pub(super) activities: Vec<&'a str>,
}

impl<'a> Decision<'a> {
    /// The split with this `entity_id` among the parts of a process.
    pub(super) fn find(
        records: &Records,
        parts: &[&'a Record],
        id: &str,
    ) -> Result<Self, LogError> {
        let stopped = |reason| LogError::Decision {
            id: id.to_owned(),
            reason,
        };
        let split = (parts.iter().copied())
            .find(|p| p.kind() == "decision-point" && p.id() == id)
            .ok_or_else(|| stopped("the process has no such decision point"))?;
        if split.text("gateway_kind") != "exclusive" || split.text("direction") != "split" {
            return Err(stopped("it is not an exclusive split"));
        }
        let mut inputs: Vec<&str> = (split.list("outcomes").iter())
            .filter_map(|o| o["test"]["input"].as_str())
            .collect();
        inputs.sort_unstable();
        inputs.dedup();
        // A split without tests shows its outcome in the step that leads straight to it, and one
        // with tests in the step that gives the value, wherever that is
        let leads = |step: &Record| {
            (records.targets(step, "followed-by").iter()).any(|to| to.path == split.path)
        };
        let gives = |step: &Record, input: &str| {
            (step.list("work_outputs").iter()).any(|o| o["label"].as_str() == Some(input))
        };
        let shows = |step| {
            inputs
                .first()
                .map_or_else(|| leads(step), |input| gives(step, input))
        };
        if inputs.len() > 1 {
            return Err(stopped("its tests compare more than one input"));
        }
        let activities: Vec<&str> = (parts.iter().copied())
            .filter(|p| p.kind() == "process-activity" && shows(p))
            .map(|p| p.text("name"))
            .collect();
        if activities.is_empty() {
            return Err(stopped("no activity of the process shows its outcome"));
        }
        Ok(Self { split, activities })
    }

    /// The labels of the outcomes, in the order of the record.
    pub(super) fn labels(&self) -> impl Iterator<Item = &'a str> {
        (self.split.list("outcomes").iter()).filter_map(|o| o["label"].as_str())
    }

    /// The label of the one outcome that the value stands for. An outcome with a test is taken
    /// when the test holds, and one without a test when the value is its label, whatever the
    /// capitals. The default outcome is taken when every other one has a test and none holds.
    pub(super) fn outcome(&self, value: &str) -> Option<&'a str> {
        let is_default = |o: &Value| o["is_default"] == Value::Bool(true);
        let outcomes = self.split.list("outcomes");
        let mut met = Vec::new();
        let mut tested = true;
        for outcome in outcomes {
            let label = outcome["label"].as_str()?;
            let holds = if outcome["test"].is_object() {
                holds(&outcome["test"], value)?
            } else {
                tested &= is_default(outcome);
                label.trim().to_lowercase() == value.trim().to_lowercase()
            };
            if holds {
                met.push(label);
            }
        }
        match met.as_slice() {
            [one] => Some(one),
            [] if tested => (outcomes.iter().find(|o| is_default(o)))?["label"].as_str(),
            _ => None,
        }
    }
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
        Value::String(text) => Some(text == logged),
        Value::Bool(value) => logged.parse::<bool>().ok().map(|logged| logged == *value),
        Value::Number(_) => order(logged, value).map(std::cmp::Ordering::is_eq),
        _ => None,
    }
}

/// How a logged number or date compares with a limit of the same kind.
fn order(logged: &str, limit: &Value) -> Option<std::cmp::Ordering> {
    if let Some(limit) = limit.as_f64() {
        return logged.trim().parse::<f64>().ok()?.partial_cmp(&limit);
    }
    let logged = Value::from(logged);
    Some(date(&logged)?.cmp(date(limit)?))
}
