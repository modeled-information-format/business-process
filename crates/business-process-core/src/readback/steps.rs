//! Which records are the steps of a process, and in which order the text tells them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::Records;
use crate::log::flow::{Order, Relation, is_step};
use crate::records::Record;
use crate::rules::comparable;

/// The steps of a process with their numbers, and its ends, which have none.
pub(crate) struct Steps<'a> {
    pub(crate) all: Vec<&'a Record>,
    pub(super) ends: Vec<&'a Record>,
    numbers: BTreeMap<&'a str, usize>,
    order: Order<'a>,
}

impl<'a> Steps<'a> {
    pub(crate) fn new(records: &'a Records, definition: &Record) -> Self {
        let mut seen = BTreeSet::new();
        let parts = records.targets(definition, "has-element").into_iter();
        let mut parts: Vec<&Record> = parts
            .filter(|part| is_step(part) && seen.insert(part.path.as_str()))
            .collect();
        parts.sort_by_key(|part| place(part));
        let (ends, parts) = parts.into_iter().partition(|part| is_end(records, part));
        let order = Order::new(records);
        let all = in_order(records, parts, &order);
        let numbers = all.iter().zip(1..);
        Self {
            numbers: numbers.map(|(step, n)| (step.path.as_str(), n)).collect(),
            all,
            ends,
            order,
        }
    }

    pub(crate) fn number(&self, record: &Record) -> Option<usize> {
        self.numbers.get(record.path.as_str()).copied()
    }

    /// Whether one is the other step, or leads to it.
    pub(super) fn leads(&self, from: &Record, to: &Record) -> bool {
        from.path == to.path
            || matches!(
                self.order.relation(from, to),
                Relation::Before | Relation::Loop
            )
    }

    /// Whether a step leads back to one that the text told before it.
    pub(super) fn goes_back(&self, from: &Record, to: &Record) -> bool {
        self.number(to) < self.number(from) && self.order.relation(from, to) == Relation::Loop
    }
}

/// Where a step stands if the links do not say it.
fn place(step: &Record) -> (bool, i64, &str) {
    let shown = step.entity()["display_order"].as_i64();
    let is_start = step.text("event_position") == "start";
    (!is_start, shown.unwrap_or(i64::MAX), step.name())
}

/// Whether the process ends here.
fn is_end(records: &Records, step: &Record) -> bool {
    step.kind() == "process-event"
        && step.text("event_position") == "end"
        && records.targets(step, "followed-by").is_empty()
}

/// Whether an outcome names this record as its next step.
pub(super) fn leads_to(outcome: &Value, to: &Record) -> bool {
    let target = outcome["target_id"].as_str();
    target.is_some_and(|target| comparable(target) == comparable(to.name()))
}

/// What comes after a step: that of its outcomes first, in their order.
pub(super) fn after<'a>(records: &'a Records, step: &Record) -> Vec<&'a Record> {
    let mut to = records.targets(step, "followed-by");
    let mut seen = BTreeSet::new();
    to.retain(|to| seen.insert(to.path.as_str()));
    let outcomes = step.list("outcomes");
    to.sort_by_key(|to| {
        let mut all = outcomes.iter();
        let place = all.position(|outcome| leads_to(outcome, to));
        place.unwrap_or(outcomes.len())
    });
    to
}

/// The steps as the text tells them. Each comes after all that always lie before it, and if it can,
/// straight after the step that leads to it.
fn in_order<'a>(
    records: &'a Records,
    mut left: Vec<&'a Record>,
    order: &Order<'_>,
) -> Vec<&'a Record> {
    let mut told: Vec<&Record> = Vec::new();
    while !left.is_empty() {
        let is_ready = |step: &Record| {
            let mut others = left.iter();
            !others.any(|other| order.relation(other, step) == Relation::Before)
        };
        let ready: Vec<usize> = (left.iter().enumerate())
            .filter(|(_, step)| is_ready(step))
            .map(|(place, _)| place)
            .collect();
        let is_at =
            |place: usize, step: &Record| left.get(place).is_some_and(|one| one.path == step.path);
        let next = (told.iter().rev())
            .flat_map(|step| after(records, step))
            .find_map(|to| ready.iter().copied().find(|place| is_at(*place, to)));
        // One step is always ready, because no two lie before each other
        let next = next.or_else(|| ready.first().copied()).unwrap_or(0);
        told.push(left.remove(next));
    }
    told
}
