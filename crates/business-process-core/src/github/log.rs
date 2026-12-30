//! The log that the records are written to, in the JSON form of OCEL 2.0.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::{Value, json};

use super::time;
use crate::log::count;

/// What an object of the log is.
#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    PullRequest,
    WorkflowRun,
    Release,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::PullRequest => "pull request",
            Self::WorkflowRun => "workflow run",
            Self::Release => "release",
        }
    }
}

/// An event as it is read.
pub(super) struct NewEvent<'a> {
    pub(super) id: String,
    pub(super) activity: &'a str,
    /// Its place among the events of the same second: a review comes before the merge.
    pub(super) rank: u8,
    pub(super) time: &'a Value,
    /// The address of the page that shows it.
    pub(super) source: &'a str,
    pub(super) attributes: Vec<(&'static str, String)>,
    pub(super) objects: &'a BTreeSet<String>,
}

/// An event log of GitHub records, and what was left out of it.
#[derive(Debug, Default)]
pub struct GitHubLog {
    objects: BTreeMap<String, Kind>,
    /// By time, rank and id, so that the same records give the same log.
    events: BTreeMap<(Timestamp, u8, InOrder), Value>,
    /// The attributes of each activity.
    types: BTreeMap<String, BTreeSet<&'static str>>,
    left_out: BTreeMap<&'static str, usize>,
    notes: Vec<String>,
}

/// An id with its numbers in their order, so that review 9 comes before review 10.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct InOrder {
    /// The id with zeros before each number, up to the length of the longest one that GitHub gives.
    padded: String,
    id: String,
}

impl InOrder {
    fn new(id: String) -> Self {
        let mut padded = String::new();
        let mut rest = id.as_str();
        while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
            let (before, number) = rest.split_at(start);
            let end = number.find(|c: char| !c.is_ascii_digit());
            let (number, after) = number.split_at(end.unwrap_or(number.len()));
            padded.push_str(before);
            padded.extend(std::iter::repeat_n(
                '0',
                20_usize.saturating_sub(number.len()),
            ));
            padded.push_str(number);
            rest = after;
        }
        padded.push_str(rest);
        Self { padded, id }
    }
}

impl GitHubLog {
    pub(super) fn object(&mut self, id: &str, kind: Kind) {
        self.objects.insert(id.to_owned(), kind);
    }

    pub(super) fn event(&mut self, event: NewEvent<'_>) {
        let Some(time) = time(event.time) else {
            self.left_out(1, "event without a time");
            return;
        };
        let mut attributes = event.attributes;
        attributes.push(("source", event.source.to_owned()));
        let names = self.types.entry(event.activity.to_owned()).or_default();
        names.extend(attributes.iter().map(|(name, _)| *name));
        let attributes = attributes.iter();
        let objects = event.objects.iter();
        let written = json!({
            "id": event.id,
            "type": event.activity,
            "time": time.to_string(),
            "attributes": attributes
                .map(|(name, value)| json!({"name": name, "value": value}))
                .collect::<Value>(),
            "relationships": objects
                .map(|id| json!({"objectId": id, "qualifier": self.qualifier(id)}))
                .collect::<Value>(),
        });
        self.events
            .insert((time, event.rank, InOrder::new(event.id)), written);
    }

    fn qualifier(&self, object: &str) -> &'static str {
        self.objects.get(object).map_or("", |kind| kind.name())
    }

    pub(super) fn left_out(&mut self, number: usize, what: &'static str) {
        if number > 0 {
            *self.left_out.entry(what).or_default() += number;
        }
    }

    pub(super) fn note(&mut self, note: String) {
        self.notes.push(note);
    }

    /// What was left out or is not known, one sentence each.
    pub fn notes(&self) -> Vec<String> {
        let left_out = self.left_out.iter();
        let left_out = left_out.map(|(what, number)| format!("left out: {number} x {what}"));
        left_out.chain(self.notes.iter().cloned()).collect()
    }

    /// The log in the JSON form of OCEL 2.0.
    pub fn to_ocel(&self) -> Value {
        let kinds = [Kind::PullRequest, Kind::Release, Kind::WorkflowRun];
        let text = |name: &&str| json!({"name": name, "type": "string"});
        json!({
            "objectTypes": kinds.map(|kind| json!({"name": kind.name(), "attributes": []})),
            "eventTypes": (self.types.iter())
                .map(|(name, all)| json!({
                    "name": name,
                    "attributes": all.iter().map(text).collect::<Value>(),
                }))
                .collect::<Value>(),
            "objects": (self.objects.iter())
                .map(|(id, kind)| json!({
                    "id": id, "type": kind.name(), "attributes": [], "relationships": [],
                }))
                .collect::<Value>(),
            "events": self.events.values().cloned().collect::<Value>(),
        })
    }

    /// How much the log holds, in a few words.
    pub fn size(&self) -> String {
        let events = count(self.events.len(), "event");
        format!("{events} of {}", count(self.objects.len(), "object"))
    }
}
