//! What a process is in every format: its steps in lanes, and the flows between them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::ids::Ids;
use super::lost::Notes;
use super::read::NOBODY;
use crate::Records;
use crate::compare::names_nobody;
use crate::parts::Parts;
use crate::readback::steps::{Steps, after, leads_to};
use crate::records::Record;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    /// The BPMN element for this kind of work.
    Task(&'static str),
    Start,
    /// An event between start and end. It is caught, or else thrown.
    Between {
        is_caught: bool,
    },
    End,
    Gateway(&'static str),
    /// An exception, at the border of the activity with this place in the list.
    Border(usize),
}

impl Shape {
    /// The BPMN element of a node, and the kind of event that it can have there.
    pub(super) fn event(self, record: &Record) -> (&'static str, Option<&'static str>) {
        let kind = match record.text("event_kind") {
            "message" => Some("message"),
            "timer" => Some("timer"),
            "condition" => Some("condition"),
            "signal" => Some("signal"),
            "error" => Some("error"),
            _ => None,
        };
        let without = |not: &[&str]| kind.filter(|kind| !not.contains(kind));
        match self {
            Self::Task(name) | Self::Gateway(name) => (name, None),
            Self::Start => ("bpmn:startEvent", without(&["error"])),
            Self::End => ("bpmn:endEvent", without(&["timer", "condition"])),
            Self::Between { is_caught } => match without(&["error"]) {
                Some(kind) if is_caught => ("bpmn:intermediateCatchEvent", Some(kind)),
                kind => {
                    let kind = kind.filter(|kind| matches!(*kind, "message" | "signal"));
                    ("bpmn:intermediateThrowEvent", kind)
                },
            },
            Self::Border(_) => ("bpmn:boundaryEvent", Some("condition")),
        }
    }
}

pub(super) struct Node<'a> {
    pub(super) id: String,
    pub(super) record: &'a Record,
    pub(super) shape: Shape,
    pub(super) lane: usize,
    /// Whether the records say that whoever has the lane does it.
    pub(super) is_in_lane: bool,
    /// Its place in the order of the text that `read-back` writes. An end has none.
    pub(super) number: Option<usize>,
}

pub(super) struct Edge<'a> {
    pub(super) id: String,
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) outcome: Option<&'a Value>,
}

impl Edge<'_> {
    pub(super) fn label(&self) -> &str {
        let label = self.outcome.and_then(|outcome| outcome["label"].as_str());
        label.unwrap_or_default().trim()
    }
}

pub(super) struct Lane<'a> {
    pub(super) id: String,
    pub(super) name: String,
    /// Nobody, for work of which no source says who does it.
    pub(super) record: Option<&'a Record>,
}

/// Somebody whom a step names itself.
pub(super) struct Resource<'a> {
    pub(super) id: String,
    pub(super) record: &'a Record,
}

pub(super) struct Model<'a> {
    pub(super) definition: &'a Record,
    pub(super) id: String,
    pub(super) nodes: Vec<Node<'a>>,
    pub(super) edges: Vec<Edge<'a>>,
    pub(super) lanes: Vec<Lane<'a>>,
    /// Everybody whom a step names itself, because several do it.
    pub(super) resources: Vec<Resource<'a>>,
    /// The places of those who do each step, among the resources.
    pub(super) performers: BTreeMap<usize, Vec<usize>>,
    /// Exceptions that are only told, each with the node where it can happen, if it has one.
    pub(super) told: Vec<(&'a Record, Option<usize>)>,
    pub(super) called: BTreeMap<usize, &'a Record>,
    pub(super) ids: Ids,
    pub(super) notes: Notes<'a>,
}

/// Notes a link to a record that only says that nobody is known.
pub(super) fn note_stand_in<'a>(notes: &mut Notes<'a>, records: &'a Records, step: &'a Record) {
    if everybody(records, step).into_iter().any(names_nobody) {
        let what = "A link to a stand-in for somebody whom the sources do not name";
        notes.lost(what, step);
    }
}

/// Who does or decides it, without a stand-in for nobody.
pub(super) fn people<'a>(records: &'a Records, step: &Record) -> Vec<&'a Record> {
    let mut all = everybody(records, step);
    all.retain(|one| !names_nobody(one));
    all
}

fn everybody<'a>(records: &'a Records, step: &Record) -> Vec<&'a Record> {
    let link = match step.kind() {
        "process-activity" => "activity-performed-by",
        "decision-point" => "decided-by",
        _ => return Vec::new(),
    };
    let mut seen = BTreeSet::new();
    let mut all = records.targets(step, link);
    all.retain(|one| seen.insert(one.path.as_str()));
    all
}

fn task(activity: &Record, is_called: bool) -> &'static str {
    match activity.text("activity_type") {
        _ if is_called => "bpmn:callActivity",
        "manual" => "bpmn:manualTask",
        "user" => "bpmn:userTask",
        "service" | "model-call" | "agent" => "bpmn:serviceTask",
        "rule" => "bpmn:businessRuleTask",
        "subprocess" => "bpmn:callActivity",
        _ => "bpmn:task",
    }
}

fn gateway(decision: &Record) -> &'static str {
    match decision.text("gateway_kind") {
        "parallel" => "bpmn:parallelGateway",
        "inclusive" => "bpmn:inclusiveGateway",
        "event-based" => "bpmn:eventBasedGateway",
        _ => "bpmn:exclusiveGateway",
    }
}

fn event(event: &Record, is_led_to: bool, leads_on: bool) -> Shape {
    match event.text("event_position") {
        "start" if !is_led_to => Shape::Start,
        "end" if !leads_on => Shape::End,
        "end" => Shape::Between { is_caught: false },
        "start" => Shape::Between { is_caught: true },
        _ => Shape::Between {
            is_caught: !matches!(event.text("event_kind"), "" | "none" | "error"),
        },
    }
}

/// The targets of a link, each once.
fn once<'a>(records: &'a Records, from: &Record, link: &str) -> Vec<&'a Record> {
    let mut seen = BTreeSet::new();
    let mut all = records.targets(from, link);
    all.retain(|one| seen.insert(one.path.as_str()));
    all
}

impl<'a> Model<'a> {
    pub(super) fn new(records: &'a Records, definition: &'a Record) -> Self {
        let mut ids = Ids::default();
        let id = ids.of(definition.name());
        let mut model = Self {
            definition,
            id,
            nodes: Vec::new(),
            edges: Vec::new(),
            lanes: Vec::new(),
            resources: Vec::new(),
            performers: BTreeMap::new(),
            told: Vec::new(),
            called: BTreeMap::new(),
            ids,
            notes: Notes::default(),
        };
        model.add_nodes(records);
        model.add_edges(records);
        model.add_lanes(records);
        model.note_awaited();
        model.note_undrawn(records);
        model.note_unnamed(records);
        model
    }

    /// The place of a record among the steps.
    fn place(&self, record: &Record) -> Option<usize> {
        let mut nodes = self.nodes.iter();
        nodes.position(|node| node.record.path == record.path)
    }

    fn add_nodes(&mut self, records: &'a Records) {
        let steps = Steps::new(records, self.definition);
        let parts = Parts::new(records, self.definition);
        let all: Vec<&Record> = steps.all.iter().chain(&steps.ends).copied().collect();
        let is_part = |one: &Record| all.iter().any(|step| step.path == one.path);
        let next = all.iter().flat_map(|step| after(records, step));
        let handlers = parts.exceptions.iter();
        let handlers = handlers.flat_map(|(one, _)| records.targets(one, "handled-by-activity"));
        let led_to: BTreeSet<&str> = next.chain(handlers).map(|to| to.path.as_str()).collect();
        for step in all.iter().copied() {
            let leads_on = after(records, step).into_iter().any(is_part);
            let called = once(records, step, "decomposed-as");
            if called.len() > 1 {
                let what = "Every process but the first that an activity is `decomposed-as`";
                self.notes.lost(what, step);
            }
            let called = called.first().copied();
            let shape = match step.kind() {
                "process-activity" => Shape::Task(task(step, called.is_some())),
                "decision-point" => Shape::Gateway(gateway(step)),
                _ => event(step, led_to.contains(step.path.as_str()), leads_on),
            };
            self.note_shape(step, shape);
            let host = self.nodes.len();
            self.called.extend(called.map(|called| (host, called)));
            let id = self.ids.of(step.name());
            self.nodes.push(Node {
                id,
                record: step,
                shape,
                lane: 0,
                is_in_lane: false,
                number: steps.number(step),
            });
            let here = parts.exceptions.iter();
            let here = here.filter(|(_, of)| of.contains(&step.path.as_str()));
            for (exception, _) in here {
                self.add_exception(records, exception, host, &is_part);
            }
        }
        let of_all = parts.exceptions.iter();
        let of_all =
            of_all.filter(|(_, of)| !all.iter().any(|step| of.contains(&step.path.as_str())));
        self.told.extend(of_all.map(|(one, _)| (*one, None)));
        for (one, _) in &self.told {
            self.notes.shown(TOLD, one);
            if !records.targets(one, "handled-by-activity").is_empty() {
                self.notes.lost(HANDLED, one);
            }
        }
    }

    /// An exception that a step of the process deals with is an event at the border of its activity.
    /// BPMN asks that such an event leads somewhere, so any other exception is only told.
    fn add_exception(
        &mut self,
        records: &'a Records,
        exception: &'a Record,
        host: usize,
        is_part: &impl Fn(&Record) -> bool,
    ) {
        let by = records.targets(exception, "handled-by-activity");
        let is_activity = |one: &&Node<'_>| matches!(one.shape, Shape::Task(_));
        let is_drawn = self.nodes.get(host).as_ref().is_some_and(is_activity)
            && by.iter().any(|by| is_part(by));
        if !is_drawn {
            self.told.push((exception, Some(host)));
            return;
        }
        self.note_condition(exception);
        let id = self.ids.of(exception.name());
        let number = self.nodes.get(host).and_then(|host| host.number);
        self.nodes.push(Node {
            id,
            record: exception,
            shape: Shape::Border(host),
            lane: 0,
            is_in_lane: false,
            number,
        });
    }

    fn note_condition(&mut self, step: &'a Record) {
        if step.text("detected_when").trim().is_empty() {
            let what =
                "The records state no condition, and BPMN asks for one, so its name stands there";
            self.notes.shown(what, step);
        }
    }

    /// The records that the drawing shows.
    pub(super) fn drawn(&self) -> Vec<&'a Record> {
        let nodes = self.nodes.iter().map(|node| node.record);
        let told = self.told.iter().map(|(one, _)| *one);
        let lanes = self.lanes.iter().filter_map(|lane| lane.record);
        let all = std::iter::once(self.definition).chain(nodes);
        let people = self.resources.iter().map(|one| one.record);
        let people = people.filter(|one| {
            let mut lanes = self.lanes.iter().filter_map(|lane| lane.record);
            !lanes.any(|lane| lane.path == one.path)
        });
        all.chain(told).chain(lanes).chain(people).collect()
    }

    pub(super) fn count(&self) -> Value {
        let count = |is_it: &dyn Fn(&Shape) -> bool| {
            let nodes = self.nodes.iter();
            nodes.filter(|node| is_it(&node.shape)).count()
        };
        json!({
            "activities": count(&|shape| matches!(shape, Shape::Task(_))),
            "decisions": count(&|shape| matches!(shape, Shape::Gateway(_))),
            "events": count(&|shape| matches!(shape, Shape::Start | Shape::Between { .. } | Shape::End)),
            "exceptions": count(&|shape| matches!(shape, Shape::Border(_))),
            "flows": self.edges.len(),
        })
    }

    fn note_shape(&mut self, step: &'a Record, shape: Shape) {
        if !step.is_current() {
            let what = "The record of this step is retired. It is drawn like any other, and its text says so";
            self.notes.shown(what, step);
        }
        if matches!(shape, Shape::Task(_)) {
            self.note_results(step);
        }
        let kind = step.text("event_kind");
        if !matches!(kind, "" | "none") && shape.event(step).1.is_none() {
            let what =
                "BPMN 2.0.2 has no event of this `event_kind` at this place, so it has no kind";
            self.notes.shown(what, step);
        }
        if shape.event(step).1 == Some("condition") {
            self.note_condition(step);
        }
        let position = step.text("event_position");
        let what = match shape {
            Shape::Task("bpmn:serviceTask") if step.text("activity_type") != "service" => {
                "An AI model or agent does it. BPMN 2.0.2 has no such task, so it is a service task"
            },
            Shape::Task("bpmn:callActivity") if step.text("activity_type") != "subprocess" => {
                "It has steps of its own, so it is a call of that process, whatever its `activity_type`"
            },
            Shape::Between { .. } if position == "start" => {
                "A step leads to this start event, so it is an event in between"
            },
            Shape::Between { .. } if position == "end" => {
                "This end event leads to a step, so it is an event in between"
            },
            _ => return,
        };
        self.notes.shown(what, step);
    }

    fn note_results(&mut self, step: &'a Record) {
        let results = step.list("work_outputs");
        if !results.is_empty() {
            let what = "A result of the work. It is a data output of its step, which the drawing does not show";
            self.notes.shown(what, step);
        }
        let mut values = results.iter().map(|one| &one["allowed_values"]);
        if values.any(|all| all.as_array().is_some_and(|all| !all.is_empty())) {
            let what = "The `allowed_values` of a result. BPMN has no list for them, so each is a text of the data output";
            self.notes.shown(what, step);
        }
    }

    fn add_edges(&mut self, records: &'a Records) {
        for from in 0..self.nodes.len() {
            let Some((record, shape)) = self.nodes.get(from).map(|one| (one.record, one.shape))
            else {
                continue;
            };
            if let Shape::Border(_) = shape {
                self.add_handler(records, from, record);
            } else {
                self.add_flows(records, from, record);
            }
        }
    }

    /// Notes what is drawn although the definition does not name it.
    fn note_unnamed(&mut self, records: &'a Records) {
        let named = records.targets(self.definition, "has-element");
        let nodes = self.nodes.iter().map(|node| node.record);
        let others = nodes.filter(|one| !named.iter().any(|named| named.path == one.path));
        for one in others {
            let what = "The definition does not name it with `has-element`, but it belongs to one of its steps";
            self.notes.shown(what, one);
        }
    }

    /// Notes the links to what is not drawn, of the kinds that no other note is about.
    fn note_undrawn(&mut self, records: &'a Records) {
        let nodes = self.nodes.iter().map(|node| node.record);
        let told = self.told.iter().map(|(one, _)| *one);
        let drawn: Vec<&'a Record> = std::iter::once(self.definition)
            .chain(nodes)
            .chain(told)
            .collect();
        let paths: BTreeSet<&str> = drawn.iter().map(|one| one.path.as_str()).collect();
        let is_lost = |one: &Record, link: &str| {
            let targets = records.targets(one, link);
            targets.iter().any(|to| !paths.contains(to.path.as_str()))
        };
        for (link, what) in UNDRAWN {
            let found = drawn.iter().filter(|one| is_lost(one, link));
            // An exception of two activities is drawn at both, but told once
            let found: BTreeMap<&str, &'a Record> = found.map(|one| (one.name(), *one)).collect();
            for one in found.into_values() {
                self.notes.lost(what, one);
            }
        }
    }

    /// Notes the decisions that BPMN does not allow, although its schema does.
    fn note_awaited(&mut self) {
        let is_awaited = |place: usize| {
            let node = self.nodes.get(place);
            let is_event = node.is_some_and(|node| {
                node.shape.event(node.record).0 == "bpmn:intermediateCatchEvent"
            });
            is_event && self.edges.iter().filter(|edge| edge.to == place).count() == 1
        };
        let nodes = self.nodes.iter().enumerate();
        let nodes = nodes.filter(|(place, node)| {
            node.shape == Shape::Gateway("bpmn:eventBasedGateway")
                && self
                    .edges
                    .iter()
                    .any(|edge| edge.from == *place && !is_awaited(edge.to))
        });
        let found: Vec<&Record> = nodes.map(|(_, node)| node.record).collect();
        for decision in found {
            self.notes.shown(AWAITED, decision);
        }
    }

    /// The flow from an exception to the step that deals with it.
    fn add_handler(&mut self, records: &'a Records, from: usize, exception: &'a Record) {
        let by = once(records, exception, "handled-by-activity");
        if by.len() > 1 {
            self.notes.lost(HANDLED, exception);
        }
        if let Some(first) = by.into_iter().find_map(|by| self.place(by)) {
            self.add_edge(from, first, None);
        }
    }

    fn add_flows(&mut self, records: &'a Records, from: usize, record: &'a Record) {
        let mut next = after(records, record);
        let known = next.len();
        next.retain(|to| self.place(to).is_some());
        if next.len() < known {
            let what = "A link `followed-by` to a step that is not part of the process";
            self.notes.lost(what, record);
        }
        let mut led: BTreeSet<&str> = BTreeSet::new();
        for outcome in record.list("outcomes") {
            let to = next.iter().find(|to| leads_to(outcome, to));
            if let Some((place, to)) = to.and_then(|to| Some((self.place(to)?, to))) {
                led.insert(to.path.as_str());
                self.add_edge(from, place, Some(outcome));
            } else {
                let what = "An outcome that does not lead to a step of the process";
                self.notes.lost(what, record);
            }
        }
        for to in next {
            if let Some(place) = self.place(to).filter(|_| !led.contains(to.path.as_str())) {
                self.add_edge(from, place, None);
            }
        }
    }

    fn add_edge(&mut self, from: usize, to: usize, outcome: Option<&'a Value>) {
        if let [Some(one), Some(other)] = [from, to].map(|place| self.nodes.get(place)) {
            let id = self.ids.of(&format!("{}_to_{}", one.id, other.id));
            self.edges.push(Edge {
                id,
                from,
                to,
                outcome,
            });
        }
    }

    fn add_lanes(&mut self, records: &'a Records) {
        let mut known: BTreeMap<Option<&str>, usize> = BTreeMap::new();
        let mut lanes: Vec<Option<usize>> = Vec::new();
        for place in 0..self.nodes.len() {
            let Some(record) = self.nodes.get(place).map(|node| node.record) else {
                continue;
            };
            note_stand_in(&mut self.notes, records, record);
            let people = people(records, record);
            if people.len() > 1 {
                self.add_performers(place, record, &people);
            }
            let by = people.first().copied();
            if by.is_none() && record.kind() != "process-activity" {
                lanes.push(None);
                continue;
            }
            let key = by.map(|by| by.path.as_str());
            let lane = *known.entry(key).or_insert_with(|| self.add_lane(by));
            lanes.push(Some(lane));
        }
        if self.lanes.iter().all(|lane| lane.record.is_none()) {
            self.lanes.clear();
            return;
        }
        let mut given = lanes.clone();
        self.fill(&mut lanes);
        // What no flow leads to has no neighbor, and nobody is named for it
        for (lane, given) in lanes.iter_mut().zip(&mut given) {
            if lane.is_none() {
                *lane = Some(*known.entry(None).or_insert_with(|| self.add_lane(None)));
                *given = *lane;
            }
        }
        for ((node, lane), given) in self.nodes.iter_mut().zip(lanes).zip(given) {
            node.lane = lane.unwrap_or_default();
            node.is_in_lane = given.is_some() || matches!(node.shape, Shape::Border(_));
        }
        for node in self.nodes.iter().filter(|node| !node.is_in_lane) {
            self.notes.shown(NEIGHBOR, node.record);
        }
    }

    /// Names everybody who does a step at the step itself, as a lane is for one only.
    fn add_performers(&mut self, place: usize, step: &'a Record, people: &[&'a Record]) {
        if step.kind() != "process-activity" {
            let what =
                "Everybody but the first who decides it. In BPMN, a decision has no performers";
            self.notes.lost(what, step);
            return;
        }
        let what = "Several do it. The first has the lane, and each is a performer of the step";
        self.notes.shown(what, step);
        for one in people {
            let mut known = self.resources.iter();
            let known = known.position(|known| known.record.path == one.path);
            let resource = known.unwrap_or_else(|| {
                let id = self.ids.of(&format!("resource_{}", one.name()));
                self.resources.push(Resource { id, record: one });
                self.resources.len() - 1
            });
            self.performers.entry(place).or_default().push(resource);
        }
    }

    /// The place of a new lane, for a role or system, or for nobody.
    fn add_lane(&mut self, by: Option<&'a Record>) -> usize {
        let name = by.map_or(NOBODY, |by| by.text("name"));
        let id = by.map_or("not_stated", Record::name);
        self.lanes.push(Lane {
            id: self.ids.of(&format!("lane_{id}")),
            name: name.to_owned(),
            record: by,
        });
        self.lanes.len() - 1
    }

    /// Puts what nobody is named for into the lane of a neighbor, those before it first.
    fn fill(&self, lanes: &mut [Option<usize>]) {
        let hosts = self.nodes.iter().enumerate();
        let hosts: Vec<(usize, usize)> = hosts
            .filter_map(|(place, node)| match node.shape {
                Shape::Border(host) => Some((host, place)),
                _ => None,
            })
            .collect();
        let forth = self.edges.iter().map(|edge| (edge.from, edge.to));
        let back = self.edges.iter().map(|edge| (edge.to, edge.from));
        let ways: Vec<(usize, usize)> = hosts.iter().copied().chain(forth).chain(back).collect();
        loop {
            let found = ways.iter().find_map(|(from, to)| {
                let lane = lanes.get(*from).copied().flatten()?;
                lanes.get(*to)?.is_none().then_some((*to, lane))
            });
            let Some((place, lane)) = found else {
                return;
            };
            if let Some(empty) = lanes.get_mut(place) {
                *empty = Some(lane);
            }
        }
    }
}

const TOLD: &str = "An exception that no step of the process deals with, or that is not one of an activity. It stands in the text of its step or of the process";
const UNDRAWN: [(&str, &str); 2] = [
    (
        "exception-of",
        "A link `exception-of` to something that is not drawn",
    ),
    (
        "has-element",
        "A link `has-element` to something that is not drawn",
    ),
];
const HANDLED: &str = "A link `handled-by-activity`: only the first step of the process that deals with an exception has a flow, and only if the exception is drawn";
const AWAITED: &str = "In BPMN 2.0.2, an event-based decision leads only to events that are awaited, and nothing else leads to them. Here that is not so, and a tool can refuse the file";
const NEIGHBOR: &str = "The records do not say who is responsible, so it stands in the lane of a neighbor and belongs to no lane";
