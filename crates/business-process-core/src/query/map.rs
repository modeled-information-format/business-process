//! The records as a map: what each one links to, and what links to it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::QueryError;
use crate::Records;
use crate::compare::names_nobody;
use crate::log::flow::is_step;
use crate::records::{Record, without_blanks};
use crate::rules::comparable;

/// The place of a record in the map.
pub(super) type Place = usize;

/// How many similar names an error gives.
const NEAR: usize = 5;

/// A link, seen from one of its ends: its type, and the other end.
pub(super) type End<'a> = (&'a str, Place);

pub(super) struct Map<'a> {
    pub(super) records: &'a Records,
    all: Vec<&'a Record>,
    places: BTreeMap<&'a str, Place>,
    out: Vec<Vec<End<'a>>>,
    into: Vec<Vec<End<'a>>>,
}

impl<'a> Map<'a> {
    pub(super) fn new(records: &'a Records) -> Self {
        let mut map = Self {
            records,
            all: records.iter().collect(),
            places: BTreeMap::new(),
            out: Vec::new(),
            into: Vec::new(),
        };
        let places = map.all.iter().zip(0..);
        map.places = places
            .map(|(one, place)| (one.path.as_str(), place))
            .collect();
        for from in records.iter() {
            let ends = records.links(from);
            let mut ends: Vec<End<'a>> = ends
                .map(|(link, to)| (link, map.place_or_new(to)))
                .collect();
            let mut seen = BTreeSet::new();
            ends.retain(|end| seen.insert(*end));
            map.out.push(ends);
        }
        // Without a link to it, a role can still stand in an attribute
        for role in records.roles() {
            map.place_or_new(role);
        }
        map.into = vec![Vec::new(); map.all.len()];
        let all = map.out.iter().enumerate();
        for (from, (link, to)) in all.flat_map(|(from, out)| out.iter().map(move |end| (from, end)))
        {
            if let Some(into) = map.into.get_mut(*to) {
                into.push((*link, from));
            }
        }
        // Else the order of the files would show in an answer
        let mut into = std::mem::take(&mut map.into);
        for ends in &mut into {
            ends.sort_by_key(|(link, from)| (*link, map.label(*from)));
        }
        map.into = into;
        map
    }

    /// An entity that no MIF record describes gets a place when a link leads to it.
    fn place_or_new(&mut self, record: &'a Record) -> Place {
        let next = self.all.len();
        let place = *self.places.entry(record.path.as_str()).or_insert(next);
        if place == next {
            self.all.push(record);
        }
        place
    }

    pub(super) fn record(&self, place: Place) -> Option<&'a Record> {
        self.all.get(place).copied()
    }

    /// Every place with its record.
    pub(super) fn iter(&self) -> impl Iterator<Item = (Place, &'a Record)> {
        self.all.iter().copied().enumerate()
    }

    /// The name by which an answer calls a record. No other record has it.
    pub(super) fn label(&self, place: Place) -> &'a str {
        self.record(place)
            .map_or("", |record| self.records.label(record))
    }

    pub(super) fn labels(&self, places: &[Place]) -> Vec<&'a str> {
        places.iter().map(|place| self.label(*place)).collect()
    }

    pub(super) fn links_out(&self, place: Place) -> &[End<'a>] {
        self.out.get(place).map_or(&[], Vec::as_slice)
    }

    pub(super) fn links_in(&self, place: Place) -> &[End<'a>] {
        self.into.get(place).map_or(&[], Vec::as_slice)
    }

    /// What a record links to by `link`.
    pub(super) fn to(&self, place: Place, link: &str) -> Vec<Place> {
        named(self.links_out(place), link)
    }

    /// What links to a record by `link`.
    pub(super) fn from(&self, place: Place, link: &str) -> Vec<Place> {
        named(self.links_in(place), link)
    }

    pub(super) fn is_kind(&self, place: Place, kind: &str) -> bool {
        self.record(place)
            .is_some_and(|record| record.kind() == kind)
    }

    /// The steps of a process, each once.
    pub(super) fn steps(&self, process: Place) -> Vec<Place> {
        let mut steps = self.to(process, "has-element");
        steps.retain(|step| self.record(*step).is_some_and(is_step));
        steps
    }

    /// The exceptions of a step that still hold.
    pub(super) fn exceptions(&self, step: Place) -> Vec<Place> {
        let mut all = self.from(step, "exception-of");
        all.retain(|one| self.record(*one).is_some_and(Record::is_current));
        all.sort_by_key(|one| self.label(*one));
        all
    }

    /// Who does a step, or decides it.
    pub(super) fn performers(&self, step: Place) -> Vec<Place> {
        let link = if self.is_kind(step, "decision-point") {
            "decided-by"
        } else {
            "activity-performed-by"
        };
        self.to(step, link)
    }

    /// Whether the records leave open who does a step, or who decides where somebody has to judge.
    pub(super) fn is_open(&self, step: Place) -> bool {
        let Some(record) = self.record(step) else {
            return false;
        };
        let has_performer = match record.kind() {
            "process-activity" => true,
            "decision-point" => {
                record.entity()["judgment_needed"] == true || !self.performers(step).is_empty()
            },
            _ => false,
        };
        let is_named = |by: &Place| self.record(*by).is_some_and(|by| !names_nobody(by));
        has_performer && !self.performers(step).iter().any(is_named)
    }

    /// The record that a person means: by its `entity_id`, its address, or its whole name.
    pub(super) fn find(&self, name: &str) -> Result<Place, QueryError> {
        let name = without_blanks(name);
        let of = |wanted: &Record| self.places.get(wanted.path.as_str()).copied();
        if let Some(found) = self.records.by_id_or_role(name).and_then(of) {
            return Ok(found);
        }
        let address = comparable(name);
        let plain = name.to_lowercase();
        let by_address = |(place, one): (Place, &Record)| {
            (comparable(&one.urn) == address && !name.is_empty()).then_some(place)
        };
        if let Some(found) = self.iter().find_map(by_address) {
            return Ok(found);
        }
        let is_named = |one: &Record| {
            let own = without_blanks(one.text("name")).to_lowercase();
            !own.is_empty() && own == plain
        };
        let named = self.iter().filter(|(_, one)| is_named(one));
        let mut named: Vec<Place> = named.map(|(place, _)| place).collect();
        // A role that nothing links to does not make the name of a record unclear
        let is_used =
            |place: &Place| *place < self.records.len() || !self.links_in(*place).is_empty();
        if named.iter().any(is_used) {
            named.retain(is_used);
        }
        match named.as_slice() {
            [one] => Ok(*one),
            [] => Err(QueryError::Unknown {
                name: name.to_owned(),
                close: self.near(&plain),
            }),
            several => Err(QueryError::Several {
                name: name.to_owned(),
                all: self
                    .labels(several)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            }),
        }
    }

    /// The step that a person means.
    pub(super) fn find_step(&self, name: &str) -> Result<Place, QueryError> {
        let place = self.find(name)?;
        match self.record(place) {
            Some(record) if !is_step(record) => Err(QueryError::NoStep {
                name: self.label(place).to_owned(),
                kind: record.kind().to_owned(),
            }),
            _ => Ok(place),
        }
    }

    /// The process that a person means. Without a name, the only one that is no subprocess of another.
    pub(super) fn find_process(&self, name: Option<&str>) -> Result<Place, QueryError> {
        let is_process = |place: &Place| self.is_kind(*place, "process-definition");
        let all = (0..self.all.len()).filter(is_process);
        let all: Vec<Place> = all.collect();
        if let Some(name) = name {
            let found = self.find(name)?;
            if is_process(&found) {
                return Ok(found);
            }
        } else {
            let is_top = |place: &&Place| self.from(**place, "decomposed-as").is_empty();
            let tops: Vec<Place> = all.iter().filter(is_top).copied().collect();
            if let [one] = tops.as_slice() {
                return Ok(*one);
            }
        }
        let known = match self.labels(&all) {
            none if none.is_empty() => "no process definition".to_owned(),
            all => all.join(", "),
        };
        Err(QueryError::Process { known })
    }

    fn near(&self, text: &str) -> Vec<String> {
        let is_near = |one: &Record| {
            let own = format!("{}\n{}", one.name(), one.text("name")).to_lowercase();
            !text.is_empty() && own.contains(text) && one.kind() != "evidence-item"
        };
        let near = self.iter().filter(|(_, one)| is_near(one));
        let near = near.map(|(place, _)| self.label(place).to_owned());
        near.take(NEAR).collect()
    }

    /// What an answer says about a record that it names.
    pub(super) fn about(&self, place: Place) -> Value {
        let mut about = json!({});
        let Some(record) = self.record(place) else {
            return about;
        };
        about["type"] = json!(record.kind());
        let texts = [
            "name",
            "status",
            "evidence_level",
            "activity_type",
            "event_position",
            "gateway_kind",
            "direction",
            "question",
        ];
        for name in texts {
            if !record.text(name).is_empty() {
                about[name] = json!(record.text(name));
            }
        }
        if record.entity()["judgment_needed"] == true {
            about["judgment_needed"] = json!(true);
        }
        let mut evidence = self.to(place, "evidenced-by");
        evidence.sort_by_key(|one| self.label(*one));
        let lists = [
            ("processes", self.from(place, "has-element")),
            ("performed_by", self.to(place, "activity-performed-by")),
            ("decided_by", self.to(place, "decided-by")),
            ("subprocesses", self.to(place, "decomposed-as")),
            ("evidence", evidence),
            ("disputed_by", self.disputes(place)),
        ];
        for (name, places) in lists {
            if !places.is_empty() {
                about[name] = json!(self.labels(&places));
            }
        }
        about["file"] = json!(record.path);
        about
    }

    /// The disagreements about a record that nobody has settled.
    pub(super) fn disputes(&self, place: Place) -> Vec<Place> {
        let mut all = self.from(place, "disputes");
        let is_open = |one: &Place| {
            let state = self.record(*one).map(|one| one.text("resolution_state"));
            state == Some("open")
        };
        all.retain(is_open);
        all.sort_by_key(|one| self.label(*one));
        all
    }
}

fn named(ends: &[End<'_>], link: &str) -> Vec<Place> {
    let mut seen = BTreeSet::new();
    let ends = ends
        .iter()
        .filter(|(name, to)| *name == link && seen.insert(*to));
    ends.map(|(_, to)| *to).collect()
}
