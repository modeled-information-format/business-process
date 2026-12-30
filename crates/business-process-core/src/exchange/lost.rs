//! What a format could not carry, with the records that it is about.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::model::{Model, Shape};
use crate::Records;
use crate::records::Record;

/// The fields of each type that BPMN carries. All others of a drawn record are lost.
const CARRIED: [(&str, &[&str]); 5] = [
    ("process-definition", &["purpose"]),
    ("process-activity", &["activity_type", "instructions"]),
    (
        "decision-point",
        &["question", "gateway_kind", "direction", "outcomes"],
    ),
    ("process-event", &["event_position", "event_kind", "timing"]),
    ("process-exception", &["detected_when", "handling"]),
];
/// Of every type.
const ALWAYS: [&str; 3] = ["name", "entity_type", "entity_id"];
const LINKS: [&str; 7] = [
    "has-element",
    "followed-by",
    "activity-performed-by",
    "decided-by",
    "decomposed-as",
    "exception-of",
    "handled-by-activity",
];

/// What is said, each with its records.
type Entries<'a> = Vec<(String, Vec<&'a Record>)>;

/// What the export itself found out.
#[derive(Default)]
pub(super) struct Notes<'a> {
    shown: Entries<'a>,
    lost: Entries<'a>,
}

fn add<'a>(all: &mut Entries<'a>, what: &str, record: &'a Record) {
    match all.iter_mut().find(|(known, _)| known == what) {
        Some((_, records)) => records.push(record),
        None => all.push((what.to_owned(), vec![record])),
    }
    all.sort_by(|(one, _), (other, _)| one.cmp(other));
}

impl<'a> Notes<'a> {
    /// It is there, but not as the records have it.
    pub(super) fn shown(&mut self, what: &str, record: &'a Record) {
        add(&mut self.shown, what, record);
    }

    pub(super) fn lost(&mut self, what: &str, record: &'a Record) {
        add(&mut self.lost, what, record);
    }
}

fn to_json(all: &Entries<'_>) -> Value {
    let all = all.iter().map(|(what, records)| {
        let ids: BTreeSet<&str> = records.iter().map(|one| one.name()).collect();
        json!({"what": what, "elements": ids})
    });
    all.collect()
}

/// What was drawn, and what was not.
pub(super) fn report(records: &Records, model: &Model<'_>) -> Value {
    let lanes = model.lanes.iter().filter_map(|lane| lane.record);
    let told = model.told.iter().map(|(one, _)| *one);
    let nodes = model.nodes.iter().map(|node| node.record);
    let drawn = std::iter::once(model.definition).chain(nodes);
    let drawn: Vec<&Record> = drawn.chain(told).chain(lanes).collect();
    let mut fields: BTreeMap<(usize, &str, &str), Vec<&Record>> = BTreeMap::new();
    let mut links: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for one in drawn.iter().copied() {
        let place = CARRIED.iter().position(|(kind, _)| *kind == one.kind());
        let carried = place.and_then(|place| CARRIED.get(place));
        let carried = carried.map_or(&[][..], |(_, fields)| fields);
        let of = one.entity().as_object().into_iter().flatten();
        for (name, value) in of {
            let name = name.as_str();
            if !(value.is_null() || ALWAYS.contains(&name) || carried.contains(&name)) {
                let place = place.unwrap_or(CARRIED.len());
                let all = fields.entry((place, one.kind(), name)).or_default();
                all.push(one);
            }
        }
        for link in one.link_types() {
            if !LINKS.contains(&link) {
                links.entry(link).or_default().push(one);
            }
        }
    }
    let mut lost: Entries<'_> = Vec::new();
    lost.extend(model.notes.lost.iter().cloned());
    let cut = drawn.iter().copied();
    let cut: Vec<&Record> = cut.filter(|one| records.is_cut(one, &LINKS)).collect();
    if !cut.is_empty() {
        let what = "A link to a record that is not in the folder";
        lost.push((what.to_owned(), cut));
    }
    let fields = fields.into_iter();
    lost.extend(fields.map(|((_, kind, name), all)| (format!("`{name}` of a {kind}"), all)));
    let links = links.into_iter();
    lost.extend(links.map(|(link, all)| (format!("The links `{link}`"), all)));
    let what =
        "The text of a record, and what its front matter has beside `entity` and `relationships`";
    lost.push((what.to_owned(), drawn.clone()));
    let mut others: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for one in records.iter() {
        if !drawn.iter().any(|drawn| drawn.path == one.path) {
            others.entry(one.kind()).or_default().push(one);
        }
    }
    let others = others.into_iter();
    lost.extend(others.map(|(kind, all)| (format!("Records of the type {kind}"), all)));
    let count = |is_it: &dyn Fn(&Shape) -> bool| {
        let nodes = model.nodes.iter();
        nodes.filter(|node| is_it(&node.shape)).count()
    };
    json!({
        "process": model.definition.name(),
        "drawn": {
            "activities": count(&|shape| matches!(shape, Shape::Task(_))),
            "decisions": count(&|shape| matches!(shape, Shape::Gateway(_))),
            "events": count(&|shape| matches!(shape, Shape::Start | Shape::Between { .. } | Shape::End)),
            "exceptions": count(&|shape| matches!(shape, Shape::Border(_))),
            "flows": model.edges.len(),
        },
        "shown_otherwise": to_json(&model.notes.shown),
        "lost": to_json(&lost),
    })
}
