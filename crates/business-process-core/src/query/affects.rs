//! What a change to a record affects.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::map::{Map, Place};
use crate::records::{Record, without_blanks};
use crate::rules::comparable;

/// The attributes that name a role or a system in words.
const IN_WORDS: [&str; 3] = ["approver_role", "tool", "source_system"];

/// The start of the address of a role.
const ROLE: &str = "urn:mif:entity:role:";

/// The links from a changed record to what it affects itself.
const ONWARD: [&str; 6] = [
    "exception-of",
    "followed-by",
    "governs-work",
    "handled-by-activity",
    "measured-by",
    "produces-information",
];

/// The links by which an effect goes on: what has such a link to an affected record is affected too.
const CARRY: [&str; 8] = [
    "assesses",
    "automates",
    "based-on-assessment",
    "commitment-under",
    "consumes-information",
    "decomposed-as",
    "exception-of",
    "has-element",
];

/// Why a record is affected: a link or an attribute, with the records at its two ends.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Reason {
    from: String,
    is_link: bool,
    name: String,
    to: String,
    /// The words of an attribute that is no identifier.
    value: Option<String>,
}

impl Reason {
    fn told(&self) -> Value {
        let by = if self.is_link { "link" } else { "field" };
        let mut told = json!({"from": self.from, by: self.name, "to": self.to});
        if let Some(value) = &self.value {
            told["value"] = json!(value);
        }
        told
    }
}

/// What is affected, with the reasons, for one distance from the change.
#[derive(Default)]
struct Round {
    found: BTreeMap<Place, BTreeSet<Reason>>,
    /// Those that the effect goes on from. A neighbor in the flow is not changed itself.
    carrying: BTreeSet<Place>,
}

impl Round {
    fn add(&mut self, place: Place, reason: Reason, is_carrying: bool) {
        self.found.entry(place).or_default().insert(reason);
        if is_carrying {
            self.carrying.insert(place);
        }
    }
}

/// The records that a change to one record affects, the nearest first, with the reasons.
pub(super) fn affects(map: &Map<'_>, changed: Place) -> Vec<(Place, Value)> {
    let mut seen = BTreeSet::from([changed]);
    let mut all = Vec::new();
    let mut round = first(map, changed);
    for distance in 1.. {
        round.found.retain(|place, _| !seen.contains(place));
        if round.found.is_empty() {
            break;
        }
        seen.extend(round.found.keys());
        let mut told: Vec<(Place, Value)> = (round.found.iter())
            .map(|(place, because)| {
                let because: Vec<Value> = because.iter().map(Reason::told).collect();
                let told =
                    json!({"element": map.label(*place), "distance": distance, "because": because});
                (*place, told)
            })
            .collect();
        told.sort_by_key(|(place, _)| map.label(*place));
        all.append(&mut told);
        let mut then = Round::default();
        for place in round
            .carrying
            .iter()
            .filter(|one| round.found.contains_key(one))
        {
            carry(map, *place, &mut then);
        }
        round = then;
    }
    all
}

/// What the change touches itself.
fn first(map: &Map<'_>, changed: Place) -> Round {
    let mut round = Round::default();
    for (link, from) in map.links_in(changed) {
        round.add(
            *from,
            linked(map, *from, link, changed),
            *link != "followed-by",
        );
    }
    for (link, to) in map.links_out(changed) {
        if ONWARD.contains(link) {
            let is_carrying = !matches!(*link, "followed-by" | "measured-by");
            round.add(*to, linked(map, changed, link, *to), is_carrying);
        }
    }
    let Some(record) = map.record(changed) else {
        return round;
    };
    for (place, other) in map.iter().filter(|(place, _)| *place != changed) {
        for (field, value) in naming(other, record) {
            // The decision before the step is a neighbor in the flow
            let is_carrying = field != "outcomes.target_id";
            let reason = stated(map, place, &field, changed, value);
            round.add(place, reason, is_carrying);
        }
    }
    for id in record
        .list("applies_to_ids")
        .iter()
        .filter_map(Value::as_str)
    {
        if let Ok(to) = map.find(id) {
            let reason = stated(map, changed, "applies_to_ids", to, None);
            round.add(to, reason, true);
        }
    }
    decided(map, changed, record, &mut round);
    round
}

/// The decisions of the same process that a result of the step decides.
fn decided(map: &Map<'_>, step: Place, record: &Record, round: &mut Round) {
    let outputs = record.list("work_outputs").iter();
    let outputs: BTreeSet<&str> = outputs.filter_map(|one| one["label"].as_str()).collect();
    if outputs.is_empty() {
        return;
    }
    let processes = map.from(step, "has-element").into_iter();
    for other in processes.flat_map(|process| map.steps(process)) {
        let outcomes = map
            .record(other)
            .map_or(&[][..], |one| one.list("outcomes"));
        let inputs = outcomes
            .iter()
            .filter_map(|one| one["test"]["input"].as_str());
        for input in inputs.filter(|input| outputs.contains(input)) {
            let value = Some(input.to_owned());
            let reason = stated(map, other, "outcomes.test.input", step, value);
            round.add(other, reason, false);
        }
    }
}

fn carry(map: &Map<'_>, place: Place, round: &mut Round) {
    for (link, from) in map.links_in(place) {
        if CARRY.contains(link) {
            round.add(*from, linked(map, *from, link, place), true);
        }
    }
    let Some(record) = map
        .record(place)
        .filter(|one| one.kind() == "process-definition")
    else {
        return;
    };
    for (other, specification) in map.iter() {
        let source = specification.text("source_definition_id");
        if !source.is_empty() && comparable(source) == comparable(record.name()) {
            let reason = stated(map, other, "source_definition_id", place, None);
            round.add(other, reason, true);
        }
    }
}

fn linked(map: &Map<'_>, from: Place, link: &str, to: Place) -> Reason {
    Reason {
        from: map.label(from).to_owned(),
        is_link: true,
        name: link.to_owned(),
        to: map.label(to).to_owned(),
        value: None,
    }
}

fn stated(map: &Map<'_>, from: Place, field: &str, to: Place, value: Option<String>) -> Reason {
    Reason {
        is_link: false,
        value,
        ..linked(map, from, field, to)
    }
}

/// The attributes of `record` that name `wanted`: by its identifier, or in words.
fn naming(record: &Record, wanted: &Record) -> BTreeSet<(String, Option<String>)> {
    // An attribute gives the short id of a role that no MIF record describes
    let short = wanted
        .urn
        .strip_prefix(ROLE)
        .filter(|_| wanted.id().is_empty());
    let id = comparable(short.unwrap_or_else(|| wanted.name()));
    let words = without_blanks(wanted.text("name")).to_lowercase();
    let mut found = BTreeSet::new();
    let mut todo = vec![(String::new(), "", record.entity())];
    while let Some((path, key, value)) = todo.pop() {
        match value {
            Value::Object(parts) => todo.extend(parts.iter().map(|(key, value)| {
                let start = if path.is_empty() { "" } else { "." };
                (format!("{path}{start}{key}"), key.as_str(), value)
            })),
            Value::Array(parts) => {
                todo.extend(parts.iter().map(|value| (path.clone(), key, value)));
            },
            Value::String(text) => {
                // An element_id belongs to an outside classification
                let is_id = key == "expected_path"
                    || (key.ends_with("_id") || key.ends_with("_ids"))
                        && !matches!(key, "entity_id" | "element_id");
                let text = without_blanks(text);
                if is_id && comparable(text) == id {
                    found.insert((path, None));
                } else if IN_WORDS.contains(&key)
                    && (text == id || !words.is_empty() && text.to_lowercase() == words)
                {
                    found.insert((path, Some(text.to_owned())));
                }
            },
            _ => {},
        }
    }
    found
}
