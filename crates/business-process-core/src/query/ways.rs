//! The ways from one step to the next, also into a subprocess and out of it again.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::map::{Map, Place};
use crate::rules::comparable;

/// A step, and the activities whose subprocess the work is in there, the outermost first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Spot {
    pub(super) step: Place,
    pub(super) calls: Vec<Place>,
}

impl Spot {
    pub(super) const fn at(step: Place) -> Self {
        Self {
            step,
            calls: Vec::new(),
        }
    }

    /// Whether both are one place in the work. A question that starts inside a subprocess does not say
    /// which activity led there, so fewer calls stand for any that end with them.
    pub(super) fn is_same(&self, other: &Self) -> bool {
        let (mut fewer, mut more) = (&self.calls, &other.calls);
        if fewer.len() > more.len() {
            std::mem::swap(&mut fewer, &mut more);
        }
        self.step == other.step && more.ends_with(fewer)
    }
}

/// The spots at which work can be in a step: one for each chain of activities that leads into its process.
pub(super) fn spots(map: &Map<'_>, step: Place) -> BTreeSet<Spot> {
    let mut found = BTreeSet::new();
    let mut todo = vec![(step, Vec::new())];
    while let Some((inner, calls)) = todo.pop() {
        let processes = map.from(inner, "has-element");
        let around = processes
            .iter()
            .map(|process| map.from(*process, "decomposed-as"));
        let around: Vec<Vec<Place>> = around.collect();
        if around.iter().any(Vec::is_empty) || around.is_empty() {
            let calls = calls.clone();
            found.insert(Spot { step, calls });
        }
        for caller in around
            .into_iter()
            .flatten()
            .filter(|one| !calls.contains(one))
        {
            let mut outer = vec![caller];
            outer.extend(&calls);
            todo.push((caller, outer));
        }
    }
    if found.is_empty() {
        found.insert(Spot::at(step));
    }
    found
}

/// One way from a step.
#[derive(Debug, Clone)]
pub(super) struct Way {
    /// Where it leads. `None` for an exception that no activity handles.
    pub(super) to: Option<Spot>,
    /// Whether the steps of a subprocess lie between the two ends.
    pub(super) is_over: bool,
    /// What an answer says about it.
    pub(super) told: Value,
}

impl Way {
    /// Whether this is what follows if a decision has this outcome.
    pub(super) fn has_outcome(&self, label: &str) -> bool {
        let own = self.told["outcome"].as_str();
        own.is_some_and(|own| own.to_lowercase() == label.to_lowercase())
    }
}

/// All ways from a spot: along the flow in the order of the outcomes, then those of exceptions.
pub(super) fn ways(map: &Map<'_>, spot: &Spot) -> Vec<Way> {
    let mut all = Vec::new();
    let mut inside = Vec::new();
    if !spot.calls.contains(&spot.step) {
        for process in map.to(spot.step, "decomposed-as") {
            let (starts, _) = ends(map, process);
            if !starts.is_empty() {
                inside.push(process);
            }
            for start in starts {
                let mut calls = spot.calls.clone();
                calls.push(spot.step);
                let mut told = told(map, spot.step, Some(start), "into");
                told["subprocess"] = json!(map.label(process));
                let to = Some(Spot { step: start, calls });
                all.push(Way {
                    to,
                    is_over: false,
                    told,
                });
            }
        }
    }
    // A subprocess that has no end gives no way back, so the flow is then the only way on
    let is_over = inside
        .iter()
        .any(|process| !ends(map, *process).1.is_empty());
    for (to, mut told) in flow(map, spot.step) {
        if !inside.is_empty() {
            told["after"] = json!(map.labels(&inside));
        }
        let calls = spot.calls.clone();
        let to = Some(Spot { step: to, calls });
        all.push(Way { to, is_over, told });
    }
    all.extend(back(map, spot).into_iter().map(|mut way| {
        if !inside.is_empty() {
            way.told["after"] = json!(map.labels(&inside));
        }
        Way { is_over, ..way }
    }));
    all.extend(exceptions(map, spot));
    all
}

/// The first steps of a process, and those of its last ones that the first ones lead to.
pub(super) fn ends(map: &Map<'_>, process: Place) -> (Vec<Place>, Vec<Place>) {
    let steps = map.steps(process);
    let starts = starts(map, &steps);
    let mut seen = BTreeSet::new();
    let mut todo = starts.clone();
    while let Some(step) = todo.pop() {
        if seen.insert(step) {
            todo.extend(after(map, step, &steps));
        }
    }
    let is_last = |step: &Place| map.to(*step, "followed-by").is_empty() && seen.contains(step);
    let last = steps.iter().copied().filter(is_last).collect();
    (starts, last)
}

/// The start events among the steps of a process. Without any, the steps that no other one leads to.
pub(super) fn starts(map: &Map<'_>, steps: &[Place]) -> Vec<Place> {
    let is_start = |step: &Place| {
        let record = map.record(*step);
        record.is_some_and(|one| one.text("event_position") == "start")
    };
    let events: Vec<Place> = steps.iter().copied().filter(is_start).collect();
    if !events.is_empty() {
        return events;
    }
    let led_to: BTreeSet<Place> = steps
        .iter()
        .flat_map(|step| after(map, *step, steps))
        .collect();
    let first = steps.iter().filter(|step| !led_to.contains(step));
    first.copied().collect()
}

/// What comes after a step inside its process: along the flow, and by its exceptions.
pub(super) fn after(map: &Map<'_>, step: Place, steps: &[Place]) -> Vec<Place> {
    let flow = flow(map, step).into_iter().map(|(to, _)| to);
    let exceptions = map.exceptions(step).into_iter();
    let handlers = exceptions.flat_map(|one| map.to(one, "handled-by-activity"));
    let mut seen = BTreeSet::new();
    let all = flow
        .chain(handlers)
        .filter(|to| steps.contains(to) && seen.insert(*to));
    all.collect()
}

/// The `followed-by` links of a step: one entry for each outcome that takes the link.
fn flow(map: &Map<'_>, step: Place) -> Vec<(Place, Value)> {
    let to = map.to(step, "followed-by");
    let outcomes = map.record(step).map_or(&[][..], |one| one.list("outcomes"));
    let is_all = map.record(step).is_some_and(|one| {
        one.text("gateway_kind") == "parallel" && one.text("direction") != "join"
    });
    let needs_judgment =
        (map.record(step)).is_some_and(|one| one.entity()["judgment_needed"] == true);
    let is_choice = !is_all && !needs_judgment && (to.len() > 1 || !outcomes.is_empty());
    let mut all = Vec::new();
    for to in &to {
        let name = map.record(*to).map(|one| comparable(one.name()));
        let leads = |outcome: &&Value| outcome["target_id"].as_str().map(comparable) == name;
        let mut mine: Vec<(usize, Value)> = (outcomes.iter().enumerate())
            .filter(|(_, outcome)| leads(outcome))
            .map(|(place, outcome)| (place, condition(outcome)))
            .collect();
        if mine.is_empty() {
            mine.push((outcomes.len(), json!({})));
        }
        // Somebody has to judge, or only one way is there: then nothing is open
        for (_, told) in mine
            .iter_mut()
            .filter(|(_, told)| is_choice && is_open(told))
        {
            told["is_not_stated"] = json!(true);
        }
        all.extend(mine.into_iter().map(|(place, more)| (place, *to, more)));
    }
    all.sort_by_key(|(place, _, _)| *place);
    let also = |one: Place| -> Vec<Place> { to.iter().copied().filter(|to| *to != one).collect() };
    let told = all.into_iter().map(|(_, one, more)| {
        let mut told = told(map, step, Some(one), "flow");
        join(&mut told, more);
        let also = also(one);
        if is_all && !also.is_empty() {
            told["also"] = json!(map.labels(&also));
        }
        (one, told)
    });
    told.collect()
}

/// What an outcome says about when it applies.
fn condition(outcome: &Value) -> Value {
    let mut told = json!({"outcome": outcome["label"]});
    for name in ["condition", "test"] {
        if !outcome[name].is_null() {
            told[name] = outcome[name].clone();
        }
    }
    if outcome["is_default"] == true {
        told["is_default"] = json!(true);
    }
    told
}

/// Whether nothing says when a way is taken.
fn is_open(told: &Value) -> bool {
    let condition = told["condition"].as_str().unwrap_or_default();
    condition.trim().is_empty() && told["test"].is_null() && told["is_default"].is_null()
}

/// The ways out of a subprocess at its end: to what follows the activity that it belongs to. Without a
/// known one, to what follows each such activity.
fn back(map: &Map<'_>, spot: &Spot) -> Vec<Way> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let mut todo = vec![spot.clone()];
    while let Some(Spot { step, calls }) = todo.pop() {
        if !map.to(step, "followed-by").is_empty() {
            continue;
        }
        let processes = map.from(step, "has-element");
        let callers = |process: &Place| map.from(*process, "decomposed-as");
        let mut callers: Vec<Place> = processes.iter().flat_map(callers).collect();
        let mut outer = calls;
        if let Some(caller) = outer.pop() {
            callers.retain(|one| *one == caller);
        }
        for caller in callers {
            for (to, _) in flow(map, caller) {
                let mut told = told(map, spot.step, Some(to), "return");
                told["activity"] = json!(map.label(caller));
                let calls = outer.clone();
                let to = Some(Spot { step: to, calls });
                found.push(Way {
                    to,
                    is_over: false,
                    told,
                });
            }
            // An activity at the end of its own process leads out of that one too
            let caller = Spot {
                step: caller,
                calls: outer.clone(),
            };
            if seen.insert(caller.clone()) {
                todo.push(caller);
            }
        }
    }
    found
}

fn exceptions(map: &Map<'_>, spot: &Spot) -> Vec<Way> {
    let all = map.exceptions(spot.step).into_iter();
    all.flat_map(|exception| handled(map, spot, exception))
        .collect()
}

/// The ways of one exception: one for each activity that handles it, or one that leads nowhere.
fn handled(map: &Map<'_>, spot: &Spot, exception: Place) -> Vec<Way> {
    let mut more = json!({"exception": map.label(exception)});
    let fields = [("condition", "detected_when"), ("handling", "handling")];
    let text = |field| map.record(exception).map_or("", |one| one.text(field));
    for (name, field) in fields.iter().filter(|(_, field)| !text(field).is_empty()) {
        more[*name] = json!(text(field));
    }
    let handlers = map.to(exception, "handled-by-activity");
    let mut handlers: Vec<Option<Place>> = handlers.into_iter().map(Some).collect();
    if handlers.is_empty() {
        handlers.push(None);
    }
    let way = |handler: Option<Place>| {
        let mut told = told(map, spot.step, handler, "exception");
        join(&mut told, more.clone());
        let calls = spot.calls.clone();
        Way {
            to: handler.map(|step| Spot { step, calls }),
            is_over: false,
            told,
        }
    };
    handlers.into_iter().map(way).collect()
}

fn told(map: &Map<'_>, from: Place, to: Option<Place>, kind: &str) -> Value {
    json!({"from": map.label(from), "to": to.map(|to| map.label(to)), "kind": kind})
}

/// Adds the parts of one object to another.
pub(super) fn join(told: &mut Value, more: Value) {
    if let (Value::Object(told), Value::Object(more)) = (told, more) {
        told.extend(more);
    }
}
