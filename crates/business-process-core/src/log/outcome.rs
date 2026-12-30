//! Which outcome of a split a logged value stands for.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Event, LogError};
use crate::Records;
use crate::outcomes::{before, date};
use crate::records::Record;

/// A split whose outcomes are counted, and the steps whose events show them.
pub(super) struct Decision<'a> {
    pub(super) split: &'a Record,
    /// The names of the activities whose events hold the value.
    pub(super) activities: Vec<&'a str>,
    /// For each name, where in the flow the activities with it come. Empty for a process without an
    /// order.
    places: BTreeMap<&'a str, Vec<Place<'a>>>,
}

/// Where in the flow an activity comes.
struct Place<'a> {
    /// The files of the steps that lead here without passing the split.
    before: BTreeSet<&'a str>,
    /// Whether the split leads here.
    after_split: bool,
    /// Whether this leads to the split.
    before_split: bool,
    /// The steps that lead to a place where this parts from the way to the split, and both ways
    /// are taken.
    beside_after: BTreeSet<&'a str>,
    /// The file of the activity itself.
    path: &'a str,
}

/// Which events of a case show a decision.
#[derive(Default)]
pub(super) struct Shown {
    /// Events whose value was given again before the split, so that the last one counts.
    pub(super) replaced: BTreeSet<usize>,
    /// Events where the log does not show whether the split was reached before the next one.
    pub(super) unsure: BTreeSet<usize>,
    /// Events after which the case went on where the split does not lead.
    pub(super) elsewhere: BTreeSet<usize>,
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
                let leads = before(records, split, |_| false);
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
        let activities: Vec<&str> = shows.iter().map(|p| p.text("name")).collect();
        let is_another = |p: &&Record| p.kind() == "process-activity" && !is_shown(&p.path);
        if (parts.iter().filter(|p| is_another(p))).any(|p| activities.contains(&p.text("name"))) {
            return Err(stopped(
                "another activity of the process has the same name as one that shows it",
            ));
        }
        let to_split = before(records, split, |_| false);
        let forks = forks(records, parts, split, &to_split);
        let mut places: BTreeMap<&str, Vec<Place<'_>>> = BTreeMap::new();
        let steps = parts.iter().filter(|p| p.kind() == "process-activity");
        for step in steps.filter(|_| is_ordered) {
            let before = before(records, step, |path| path == split.path);
            let place = Place {
                after_split: before.contains(split.path.as_str()),
                before_split: to_split.contains(step.path.as_str()),
                beside_after: (forks.iter())
                    .filter(|fork| fork.has_beside(step, &before))
                    .flat_map(|fork| fork.before.iter().copied())
                    .collect(),
                before,
                path: step.path.as_str(),
            };
            places.entry(step.text("name")).or_default().push(place);
        }
        Ok(Self {
            split,
            activities,
            places,
        })
    }

    /// Whether an event is one of those that hold the value.
    pub(super) fn is_shown_by(&self, event: &Event) -> bool {
        self.activities.contains(&event.activity.as_str())
    }

    /// Which events of one case show no decision of their own. `case` holds the events in the
    /// order in which they happened, each with its number. `has_value` says which of the events of
    /// these activities hold a value.
    ///
    /// A value counts if the split was reached with it. So of two values one after the other, the
    /// first counts only if the split came in between.
    pub(super) fn shown(
        &self,
        case: &[(usize, &Event)],
        has_value: impl Fn(&Event) -> bool,
    ) -> Shown {
        let mut shown = Shown::default();
        let mut last: Option<(usize, &Event)> = None;
        // Whether the split was passed since the last value, and what speaks against being sure
        let (mut is_passed, mut is_unclear, mut is_elsewhere) = (false, false, false);
        for &(number, event) in case {
            let is_value = self.is_shown_by(event) && has_value(event);
            let Some((earlier, before)) = last else {
                last = is_value.then_some((number, event));
                continue;
            };
            if !is_value {
                let passes = self.passes(before, event);
                is_passed |= passes == Some(true);
                is_unclear |= passes.is_none();
                is_elsewhere |= self.goes_elsewhere(before, event);
                continue;
            }
            last = Some((number, event));
            let (is_replaced, is_sure) = self.replaces(before, event, is_passed);
            shown.replaced.extend(is_replaced.then_some(earlier));
            let moments = [before, event].map(|e| e.time.map(|time| time.moment));
            // In a case that is not in the order of time, the later value can stand first
            let has_order = matches!(moments, [Some(one), Some(next)] if one < next);
            let is_unsure = !is_sure || (is_replaced && (is_unclear || !has_order));
            shown.unsure.extend(is_unsure.then_some(earlier));
            let is_left = is_elsewhere && !is_passed && !is_replaced;
            shown.elsewhere.extend(is_left.then_some(earlier));
            (is_passed, is_unclear, is_elsewhere) = (false, false, false);
        }
        if let Some((last, _)) = last.filter(|_| is_elsewhere && !is_passed) {
            shown.elsewhere.insert(last);
        }
        shown
    }

    /// The places in the flow that an event can stand for: several if activities share its name.
    fn places(&self, event: &Event) -> &[Place<'a>] {
        let places = self.places.get(event.activity.as_str());
        places.map_or(&[], Vec::as_slice)
    }

    /// Whether each place of one event leads to each place of another without passing the split,
    /// or `None` if only some do.
    fn leads(&self, from: &Event, to: &Event) -> Option<bool> {
        let from = self.places(from);
        let leads = (self.places(to).iter())
            .flat_map(|to| from.iter().map(|from| to.before.contains(from.path)));
        all_or_none(leads)
    }

    /// Whether the split lies between two events, whatever way the case took. `None` if the names
    /// of the activities leave it open.
    fn passes(&self, from: &Event, to: &Event) -> Option<bool> {
        let after = all_or_none(self.places(to).iter().map(|to| to.after_split));
        match (after, self.leads(from, to)) {
            (Some(false), _) | (_, Some(true)) => Some(false),
            (Some(true), Some(false)) => Some(true),
            _ => None,
        }
    }

    /// Whether the case went on where neither the split leads, nor a way to the split.
    fn goes_elsewhere(&self, from: &Event, to: &Event) -> bool {
        let is_beside = |to: &Place<'_>| {
            (self.places(from).iter()).any(|from| to.beside_after.contains(from.path))
        };
        let is_elsewhere = |to: &Place<'_>| !(to.after_split || to.before_split || is_beside(to));
        self.leads(from, to) == Some(true) && self.places(to).iter().all(is_elsewhere)
    }

    /// Whether an event may show that the split was passed.
    pub(super) fn may_pass(&self, event: &Event) -> bool {
        self.places(event).iter().any(|place| place.after_split)
    }

    /// Whether `next` gives the value again before the split, and whether that is sure.
    fn replaces(&self, event: &Event, next: &Event, is_passed: bool) -> (bool, bool) {
        if is_passed {
            return (false, true);
        }
        let places = self.places(next);
        let is_after = places.iter().any(|place| place.after_split);
        match self.leads(event, next) {
            _ if places.is_empty() => (true, false),
            // Only by way of the split, or in a way that the records do not have
            Some(false) => (false, is_after),
            Some(true) => (true, !is_after),
            None => (true, false),
        }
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

/// What all of these say, or `None` if they differ. Nothing says no.
fn all_or_none(mut all: impl Iterator<Item = bool>) -> Option<bool> {
    let first = all.next().unwrap_or(false);
    all.all(|one| one == first).then_some(first)
}

/// A split where several ways are taken at once, and one of them leads to the decision.
struct Fork<'a> {
    /// The steps that lead here without passing the decision.
    before: BTreeSet<&'a str>,
    /// The first steps of its ways, and whether they lead to the decision.
    ways: Vec<(&'a str, bool)>,
}

impl Fork<'_> {
    /// Whether a step is on one of the ways, while another one leads to the decision.
    fn has_beside(&self, step: &Record, before: &BTreeSet<&str>) -> bool {
        let is_on = |way: &str| way == step.path || before.contains(way);
        (self.ways.iter().enumerate()).any(|(n, (way, _))| {
            let mut others = self.ways.iter().enumerate();
            is_on(way) && others.any(|(other, (_, leads))| other != n && *leads)
        })
    }
}

/// The forks on the way to a decision. `to_split` holds the steps that lead to it.
fn forks<'a>(
    records: &'a Records,
    parts: &[&'a Record],
    split: &Record,
    to_split: &BTreeSet<&str>,
) -> Vec<Fork<'a>> {
    let is_fork = |p: &&&'a Record| {
        p.kind() == "decision-point"
            && p.text("direction") == "split"
            && matches!(p.text("gateway_kind"), "parallel" | "inclusive")
            && to_split.contains(p.path.as_str())
    };
    let fork = |p: &&'a Record| {
        let way = |to: &'a Record| {
            let path = to.path.as_str();
            (path, path == split.path || to_split.contains(path))
        };
        Fork {
            before: before(records, p, |path| path == split.path),
            ways: (records.targets(p, "followed-by").into_iter().map(way)).collect(),
        }
    };
    parts.iter().filter(is_fork).map(fork).collect()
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
