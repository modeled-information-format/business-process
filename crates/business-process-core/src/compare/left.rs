//! What a comparison passes over. It says so, because nobody can tell its silence from agreement.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::sides::{Match, Matches, PERFORMERS, Side, definitions};
use super::{by_name, is_run, plain};
use crate::Records;
use crate::parts::{Parts, governed};
use crate::records::Record;

/// The fields that are compared, or that are about the record and not about the process.
const FIELDS: [&str; 13] = [
    "applies_to_ids",
    "confirmations",
    "definition_version",
    "display_order",
    "entity_id",
    "entity_type",
    "evidence_level",
    "log_names",
    "model_state",
    "name",
    "process_key",
    "statements",
    "status",
];

/// The links that are compared, or that say where a record belongs or comes from.
const LINKS: [&str; 7] = [
    "activity-performed-by",
    "decided-by",
    "evidenced-by",
    "followed-by",
    "governs-work",
    "has-element",
    "variant-of",
];

/// The rules whose `applies_to_ids` name two steps in their order.
const ORDERED: [&str; 3] = ["precedence", "response", "succession"];

/// The records that were passed over, in groups with the reason. One thing can be several records,
/// such as the two of a pair.
#[derive(Debug, Default)]
pub(super) struct Left<'a> {
    groups: BTreeMap<String, BTreeMap<Vec<&'a str>, Vec<&'a Record>>>,
}

impl<'a> Left<'a> {
    pub(super) fn add(&mut self, why: &str, thing: impl IntoIterator<Item = &'a Record>) {
        let thing = by_name(thing.into_iter());
        let key = thing.iter().map(|one| one.path.as_str()).collect();
        let group = self.groups.entry(why.to_owned()).or_default();
        group.insert(key, thing);
    }

    fn each(&mut self, why: &str, all: impl IntoIterator<Item = &'a Record>) {
        for one in all {
            self.add(why, [one]);
        }
    }

    /// How many things were passed over.
    pub(super) fn count(&self) -> usize {
        self.groups.values().map(BTreeMap::len).sum()
    }

    pub(super) fn to_json(&self) -> Value {
        let groups = self.groups.iter().map(|(why, things)| {
            let elements = by_name(things.values().flatten().copied());
            let elements: Value = elements.iter().map(|one| one.name()).collect();
            json!({"why": why, "count": things.len(), "elements": elements})
        });
        groups.collect()
    }

    /// The records of one definition that are not compared at all.
    pub(super) fn of_side(&mut self, side: &Side<'a>) {
        self.each(
            "they no longer hold, or are only about what no longer holds",
            side.past.iter().copied(),
        );
        for one in &side.left {
            let why = if one.kind() == "decision-point" {
                "joins, and parallel and inclusive splits, count only for the order".to_owned()
            } else {
                format!("records of the type {} are not compared", one.kind())
            };
            self.add(&why, [*one]);
        }
    }

    /// The records that belong to none of the compared definitions.
    pub(super) fn beside(&mut self, records: &'a Records, first: &Record, others: &[Side<'a>]) {
        let all = definitions(records);
        let is_in = |one: &&Record| {
            let mut others = others.iter();
            one.path == first.path || others.any(|side| side.definition.path == one.path)
        };
        let named = "these definitions were not named, have another `process_key`, or are `to-be` or `retired`";
        self.each(named, all.iter().copied().filter(|one| !is_in(one)));
        let follows = |run: &&Record| {
            let of = records.targets(run, "run-of");
            of.iter().any(|one| one.path == first.path)
        };
        let runs = records.iter().filter(|one| is_run(one) && !follows(one));
        self.each(
            "these runs follow another definition than the first one",
            runs,
        );
        let mut own = BTreeSet::new();
        for definition in all {
            let parts = Parts::new(records, definition);
            let exceptions = parts.exceptions.into_iter().map(|(one, _)| one);
            let all = parts.named.into_iter().chain(exceptions);
            let all = all.chain(parts.rules).chain(parts.past);
            own.extend(all.map(|one| one.path.as_str()));
        }
        let kinds = ["process-exception", "process-rule"];
        let lost = records.iter();
        let lost =
            lost.filter(|one| kinds.contains(&one.kind()) && !own.contains(one.path.as_str()));
        self.each("they belong to no process definition", lost);
    }
}

/// What two definitions say in fields and links that nothing compares.
pub(super) struct Fields<'a, 'c> {
    pub(super) records: &'a Records,
    pub(super) definitions: [&'a Record; 2],
    pub(super) matches: &'c Matches<'a>,
}

impl<'a> Fields<'a, '_> {
    /// Names what is not the same in the definitions themselves, and in the records that both have.
    pub(super) fn add(&self, left: &mut Left<'a>) {
        self.of_pair(self.definitions, "the process", left);
        for Match { ours, theirs, .. } in &self.matches.both {
            let kind = match ours.kind() {
                "decision-point" => "a decision",
                "process-event" => "an event",
                "process-exception" => "an exception",
                "process-rule" => "a rule",
                _ => "an activity",
            };
            self.of_pair([ours, theirs], kind, left);
        }
    }

    fn of_pair(&self, pair: [&'a Record; 2], kind: &str, left: &mut Left<'a>) {
        let [ours, theirs] = pair;
        if ours.path == theirs.path {
            return;
        }
        let empty = Map::new();
        let fields = pair.map(|one| one.entity().as_object().unwrap_or(&empty));
        let names: BTreeSet<&String> = fields.iter().flat_map(|one| one.keys()).collect();
        let is_known = |name: &str| {
            // What the process is called decides nothing, so it can only be named
            (FIELDS.contains(&name) && !(name == "name" && kind == "the process"))
                || (name == "outcomes" && ours.kind() == "decision-point")
        };
        let links = pair.map(|one| self.links(one));
        let differ = names.into_iter().filter(|name| {
            let [ours, theirs] = fields.map(|one| one.get(*name).map_or(Value::Null, normal));
            !is_known(name) && ours != theirs
        });
        let kinds: BTreeSet<&String> = links.iter().flat_map(BTreeMap::keys).collect();
        let [our_links, their_links] = &links;
        let links = kinds
            .into_iter()
            .filter(|link| our_links.get(*link) != their_links.get(*link));
        for name in differ.chain(links) {
            let why = format!("`{name}` of {kind} is not the same, or only one side states it");
            left.add(&why, pair);
        }
        let about = pair.map(|rule| self.keys(governed(self.records, rule)));
        if ours.kind() == "process-rule" && about[0] != about[1] {
            left.add("what a rule is about is not the same", pair);
        } else if ORDERED.contains(&ours.text("order_template")) {
            let [ours, theirs] = pair.map(|rule| self.in_order(rule));
            if ours.is_empty() != theirs.is_empty() {
                let why = "only one of two rules says in which order it takes the steps";
                left.add(why, pair);
            } else if ours != theirs {
                left.add("what a rule is about is not in the same order", pair);
            }
        }
    }

    /// Where the links lead that nothing compares, by their type.
    fn links(&self, from: &Record) -> BTreeMap<String, BTreeSet<String>> {
        let types = from.link_types().into_iter();
        let types = types.filter(|link| !LINKS.contains(link));
        types
            .map(|link| (link.to_owned(), self.keys(self.records.targets(from, link))))
            .collect()
    }

    /// The steps in the list of a rule, in its order.
    fn in_order(&self, rule: &Record) -> Vec<String> {
        let ids = rule.list("applies_to_ids").iter();
        let steps = ids.filter_map(|id| self.records.by_id(id.as_str()?));
        steps.map(|step| self.key(step)).collect()
    }

    fn keys(&self, all: Vec<&Record>) -> BTreeSet<String> {
        all.into_iter().map(|one| self.key(one)).collect()
    }

    /// A record in a form that is the same for what is the same on both sides.
    fn key(&self, one: &Record) -> String {
        let is_one = |record: &Record| record.path == one.path;
        if self.definitions.iter().any(|definition| is_one(definition)) {
            return "the process".to_owned();
        }
        let mut both = self.matches.both.iter();
        if let Some(same) = both.find(|m| is_one(m.ours) || is_one(m.theirs)) {
            return same.ours.path.clone();
        }
        // A role and an organization unit can be the same under one name
        let is_performer = PERFORMERS.contains(&one.kind());
        let kind = if is_performer {
            "performer"
        } else {
            one.kind()
        };
        format!("{kind} {}", self.matches.canonical(one.text("name")))
    }
}

/// A value in the form in which two are compared. What is empty is as if it were not there.
fn normal(value: &Value) -> Value {
    match value {
        Value::String(text) if text.trim().is_empty() => Value::Null,
        Value::String(text) => Value::String(plain(text)),
        Value::Array(all) if all.is_empty() => Value::Null,
        Value::Array(all) => all.iter().map(normal).collect(),
        Value::Object(all) => {
            let all = all.iter().map(|(name, one)| (name.clone(), normal(one)));
            let mut all: Vec<_> = all.filter(|(_, one)| !one.is_null()).collect();
            all.sort_by(|(one, _), (other, _)| one.cmp(other));
            Value::Object(all.into_iter().collect())
        },
        _ => value.clone(),
    }
}
