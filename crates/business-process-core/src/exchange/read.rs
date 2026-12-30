//! Reads a BPMN file, also one that another tool wrote, into drafts of records.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

use roxmltree::{Document, Node, NodeId};
use serde_json::{Map, Value, json};

use super::feel;
use super::import::ImportError;
use crate::log::record::uuid;

const BPMN: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const DRAWING: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
/// The attributes that `export-bpmn` writes beside those of BPMN.
const MIF: &str = "urn:mif:business-process";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// Elements that say the same as others, or that are read with the element around them.
const KNOWN: [&str; 3] = ["incoming", "outgoing", "flowNodeRef"];
/// Attributes that are read, or that say nothing about the work.
const READ: [&str; 18] = [
    "id",
    "name",
    "targetNamespace",
    "exporter",
    "exporterVersion",
    "expressionLanguage",
    "typeLanguage",
    "processRef",
    "isExecutable",
    "sourceRef",
    "targetRef",
    "attachedToRef",
    "cancelActivity",
    "gatewayDirection",
    "calledElement",
    "language",
    "default",
    "isMarkerVisible",
];
/// What BPMN takes an attribute to be if it is missing. Written out, it says nothing new.
const USUAL: [(&str, &str); 12] = [
    ("completionQuantity", "1"),
    ("startQuantity", "1"),
    ("isForCompensation", "false"),
    ("triggeredByEvent", "false"),
    ("isInterrupting", "true"),
    ("parallelMultiple", "false"),
    ("instantiate", "false"),
    ("eventGatewayType", "Exclusive"),
    ("processType", "None"),
    ("isClosed", "false"),
    ("implementation", "##unspecified"),
    ("implementation", "##WebService"),
];

/// A record to be.
#[derive(Debug)]
pub(super) struct Draft {
    pub(super) id: String,
    pub(super) urn: String,
    pub(super) kind: &'static str,
    pub(super) entity: Map<String, Value>,
    /// Each link with the address that it leads to.
    pub(super) links: Vec<(&'static str, String)>,
}

impl Draft {
    fn set(&mut self, field: &str, value: Value) {
        self.entity.insert(field.to_owned(), value);
    }

    fn link(&mut self, kind: &'static str, to: &str) {
        let link = (kind, to.to_owned());
        if !self.links.contains(&link) {
            self.links.push(link);
        }
    }

    /// Adds a text to a field that can have one only.
    fn tell(&mut self, field: &str, text: &str) {
        let known = self.entity.get(field).and_then(Value::as_str);
        let whole = known.map_or_else(|| text.to_owned(), |known| format!("{known}\n\n{text}"));
        self.set(field, json!(whole));
    }

    /// Adds an item to a field that is a list.
    fn add(&mut self, field: &str, item: Value) {
        let list = self.entity.entry(field).or_insert_with(|| json!([]));
        if let Some(list) = list.as_array_mut() {
            list.push(item);
        }
    }

    pub(super) fn name(&self) -> &str {
        let name = self.entity.get("name").and_then(Value::as_str);
        name.unwrap_or_default()
    }

    fn is_split(&self) -> bool {
        self.entity.get("direction").is_some_and(|to| to == "split")
    }
}

/// What is said, each with the elements of the file.
#[derive(Debug, Default)]
pub(super) struct Said(BTreeMap<String, BTreeSet<String>>);

impl Said {
    fn add(&mut self, what: &str, element: &str) {
        let elements = self.0.entry(what.to_owned()).or_default();
        elements.insert(element.to_owned());
    }

    pub(super) fn to_json(&self) -> Value {
        let all = self.0.iter();
        all.map(|(what, elements)| json!({"what": what, "elements": elements}))
            .collect()
    }
}

/// What was read of a file.
#[derive(Debug, Default)]
pub(super) struct Found {
    pub(super) drafts: Vec<Draft>,
    pub(super) otherwise: Said,
    pub(super) left: Said,
    pub(super) flows: usize,
}

struct Reader<'a, 'i> {
    digest: &'a str,
    /// The language of an expression that names none.
    language: &'a str,
    found: Found,
    /// The draft of each element, by the `id` of the element.
    of: BTreeMap<String, usize>,
    /// The lane of each step, by the `id` of the step.
    lanes: BTreeMap<String, usize>,
    /// The names of the pools, by the process that they show.
    pools: BTreeMap<&'a str, Node<'a, 'i>>,
    seen: HashSet<NodeId>,
    /// The records that several activities name, because somebody copied one in another tool.
    copied: BTreeSet<&'a str>,
}

fn is_bpmn(node: Node<'_, '_>) -> bool {
    node.tag_name().namespace() == Some(BPMN)
}

/// The BPMN elements directly in this one.
fn children<'a, 'i>(node: Node<'a, 'i>) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children().filter(|child| is_bpmn(*child))
}

fn named<'a, 'i>(node: Node<'a, 'i>, name: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    children(node).filter(move |child| child.tag_name().name() == name)
}

fn is_own(node: Node<'_, '_>) -> bool {
    node.has_attribute((MIF, "record"))
}

fn text_of(node: Node<'_, '_>) -> String {
    let parts = node.descendants().filter(Node::is_text);
    parts.filter_map(|part| part.text()).collect()
}

/// The `id` of the element, or that of the nearest one around it that has one.
fn id_of(node: Node<'_, '_>) -> String {
    let id = node.ancestors().find_map(|one| one.attribute("id"));
    id.unwrap_or_else(|| node.tag_name().name()).to_owned()
}

/// A reference without the prefix that tools may put before it.
fn reference(text: &str) -> &str {
    text.rsplit_once(':').map_or(text, |(_, name)| name)
}

/// Whether the decision that the flow leaves names it as its usual way.
fn is_default(flow: Node<'_, '_>) -> bool {
    let id = flow.attribute("id");
    let source = flow.attribute("sourceRef").map(reference);
    let mut others = flow.parent().into_iter().flat_map(children);
    let source = others.find(|one| source.is_some() && one.attribute("id") == source);
    id.is_some()
        && source
            .and_then(|one| one.attribute("default"))
            .map(reference)
            == id
}

/// The record type of an element, with the kind that BPMN gives it.
fn step(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "userTask" => ("process-activity", "user"),
        "manualTask" => ("process-activity", "manual"),
        "serviceTask" | "scriptTask" => ("process-activity", "service"),
        "businessRuleTask" => ("process-activity", "rule"),
        "task" | "sendTask" | "receiveTask" => ("process-activity", "not-stated"),
        "callActivity" | "subProcess" | "adHocSubProcess" | "transaction" => {
            ("process-activity", "subprocess")
        },
        "exclusiveGateway" => ("decision-point", "exclusive"),
        "parallelGateway" => ("decision-point", "parallel"),
        "inclusiveGateway" | "complexGateway" => ("decision-point", "inclusive"),
        "eventBasedGateway" => ("decision-point", "event-based"),
        "startEvent" => ("process-event", "start"),
        "endEvent" => ("process-event", "end"),
        "intermediateCatchEvent" | "intermediateThrowEvent" => ("process-event", "intermediate"),
        "boundaryEvent" => ("process-exception", "exception"),
        _ => return None,
    })
}

/// The records that several elements name, apart from events at a border: `export-bpmn` draws an
/// exception of two activities at both.
fn copied<'a>(root: Node<'a, '_>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let all = root.descendants();
    let all = all.filter(|one| one.tag_name().name() != "boundaryEvent");
    all.filter_map(|one| one.attribute((MIF, "record")))
        .filter(|record| !seen.insert(*record))
        .collect()
}

/// Reads the text of a BPMN file. The digest tells its elements apart from those of other files.
pub(super) fn read(text: &str, digest: &str) -> Result<Found, ImportError> {
    let document = Document::parse(text).map_err(|error| match error {
        roxmltree::Error::DtdDetected => ImportError::DocumentType,
        source => ImportError::Xml { source },
    })?;
    let root = document.root_element();
    if root.tag_name().name() != "definitions" || !is_bpmn(root) {
        return Err(ImportError::NotBpmn);
    }
    let mut reader = Reader {
        digest,
        language: root.attribute("expressionLanguage").unwrap_or_default(),
        found: Found::default(),
        of: BTreeMap::new(),
        lanes: BTreeMap::new(),
        pools: BTreeMap::new(),
        seen: HashSet::from([root.id()]),
        copied: copied(root),
    };
    reader.add_pools(root);
    let mut scopes = Vec::new();
    let mut next = VecDeque::new();
    for process in named(root, "process") {
        next.push_back((process, reader.add_process(process)?));
    }
    while let Some((scope, definition)) = next.pop_front() {
        reader.add_lanes(scope)?;
        for node in children(scope) {
            next.extend(reader.add_step(node, definition)?);
        }
        scopes.push(scope);
    }
    if scopes.is_empty() {
        return Err(ImportError::NoProcess);
    }
    for scope in &scopes {
        reader.connect(*scope);
    }
    reader.name_the_rest(root);
    Ok(reader.found)
}

impl<'a, 'i> Reader<'a, 'i> {
    /// Another way to say it than the file has.
    fn otherwise(&mut self, what: &str, node: Node<'_, '_>) {
        self.found.otherwise.add(what, &id_of(node));
    }

    fn leave(&mut self, what: &str, node: Node<'_, '_>) {
        self.found.left.add(what, &id_of(node));
    }

    fn draft(&self, node: Node<'_, '_>) -> Option<&Draft> {
        self.found.drafts.get(self.place(node.attribute("id")?)?)
    }

    fn place(&self, id: &str) -> Option<usize> {
        self.of.get(reference(id)).copied()
    }

    /// Makes a draft of an element. If the file names the record that it comes from, that one returns.
    fn add_draft(&mut self, node: Node<'a, 'i>, kind: &'static str) -> Result<usize, ImportError> {
        self.seen.insert(node.id());
        let place = self.found.drafts.len();
        let id = node.attribute("id").map_or_else(
            || format!("{}_{place}", node.tag_name().name()),
            str::to_owned,
        );
        if self.of.insert(id.clone(), place).is_some() {
            return Err(ImportError::Again { id });
        }
        let record = node.attribute((MIF, "record"));
        let record = record.filter(|urn| urn.len() > 8 && urn.starts_with("urn:mif:"));
        let entity = node.attribute((MIF, "entity")).unwrap_or(&id);
        if let Some(same) = record.and_then(|record| self.drawn_twice(node, record)) {
            self.of.insert(id, same);
            return Ok(same);
        }
        let is_taken = |one: &Draft| Some(one.urn.as_str()) == record || one.id == entity;
        let is_copy = record.is_some() && self.found.drafts.iter().any(is_taken);
        if is_copy {
            let what =
                "It names the record of another element, as a copy does, so it is a new record";
            self.otherwise(what, node);
        }
        let urn = record.filter(|_| !is_copy).map_or_else(
            || format!("urn:mif:{}", uuid(&json!([self.digest, id]))),
            str::to_owned,
        );
        let entity = if is_copy { id } else { entity.to_owned() };
        self.found.drafts.push(Draft {
            id: self.free(&entity),
            urn,
            kind,
            entity: Map::new(),
            links: Vec::new(),
        });
        Ok(place)
    }

    /// The draft of an exception that is drawn at another activity too.
    fn drawn_twice(&self, node: Node<'_, '_>, record: &str) -> Option<usize> {
        let host = node.attribute("attachedToRef")?;
        let mut others = node.parent()?.children();
        let host = others.find(|one| one.attribute("id") == Some(reference(host)))?;
        let is_copy = host
            .attribute((MIF, "record"))
            .is_some_and(|of| self.copied.contains(of));
        let mut drafts = self.found.drafts.iter();
        let same = drafts.position(|one| one.urn == record && one.kind == "process-exception");
        same.filter(|_| !is_copy)
    }

    /// The `entity_id`, with a number if a record has it already.
    fn free(&self, id: &str) -> String {
        let is_used = |id: &str| self.found.drafts.iter().any(|one| one.id == id);
        let mut found = id.to_owned();
        let mut number = 1;
        while is_used(&found) {
            number += 1;
            found = format!("{id}_{number}");
        }
        found
    }

    fn set_name(&mut self, node: Node<'_, '_>, place: usize, other: Option<&str>) {
        let given = node
            .attribute("name")
            .filter(|name| !name.trim().is_empty());
        let given = given.or(other).map(str::to_owned);
        if given.is_none() {
            self.otherwise("It has no name, so its `id` stands there", node);
        }
        if let Some(draft) = self.found.drafts.get_mut(place) {
            let name = given.unwrap_or_else(|| draft.id.clone());
            draft.set("name", json!(name));
        }
    }

    fn add_pools(&mut self, root: Node<'a, 'i>) {
        for collaboration in named(root, "collaboration") {
            self.seen.insert(collaboration.id());
            for pool in named(collaboration, "participant") {
                self.add_pool(pool);
            }
        }
    }

    fn add_pool(&mut self, pool: Node<'a, 'i>) {
        self.seen.insert(pool.id());
        if let Some(process) = pool.attribute("processRef") {
            self.pools.insert(reference(process), pool);
        } else {
            self.leave("A pool without a process", pool);
        }
    }

    fn add_process(&mut self, node: Node<'a, 'i>) -> Result<usize, ImportError> {
        let place = self.add_draft(node, "process-definition")?;
        let pool = node.attribute("id").and_then(|id| self.pools.get(id));
        let pool = pool
            .copied()
            .and_then(|pool| Some((pool, pool.attribute("name")?)));
        self.set_name(node, place, pool.map(|(_, name)| name));
        let name = self.found.drafts.get(place).map_or("", Draft::name);
        if let Some((pool, _)) = pool.filter(|(_, pool)| *pool != name) {
            let what = "The name of a pool, which is not the name of its process";
            self.leave(what, pool);
        }
        self.define(place);
        self.add_texts(node, place);
        Ok(place)
    }

    /// What every definition has to state, whatever the file says.
    fn define(&mut self, place: usize) {
        if let Some(draft) = self.found.drafts.get_mut(place) {
            draft.set("process_key", json!(draft.id.clone()));
            draft.set("model_state", json!("as-documented"));
        }
    }

    fn add_lanes(&mut self, scope: Node<'a, 'i>) -> Result<(), ImportError> {
        let sets = named(scope, "laneSet").flat_map(|set| set.descendants());
        for node in sets.filter(|node| is_bpmn(*node)) {
            match node.tag_name().name() {
                "laneSet" | "childLaneSet" => {
                    self.seen.insert(node.id());
                },
                "lane" => self.add_lane(node)?,
                _ => {},
            }
        }
        Ok(())
    }

    /// A lane is a role, if the file does not say that it is something else.
    fn add_lane(&mut self, node: Node<'a, 'i>) -> Result<(), ImportError> {
        if named(node, "childLaneSet").next().is_some() {
            self.leave("That a lane is a part of another one", node);
        }
        let kind = match node.attribute((MIF, "type")) {
            Some("nobody") => {
                self.seen.insert(node.id());
                return Ok(());
            },
            Some("organization-unit") => "organization-unit",
            Some("component") => "component",
            Some("technology") => "technology",
            _ => "role",
        };
        let place = self.add_draft(node, kind)?;
        self.set_name(node, place, None);
        self.add_texts(node, place);
        for step in named(node, "flowNodeRef") {
            let step = text_of(step);
            self.lanes.insert(reference(step.trim()).to_owned(), place);
        }
        Ok(())
    }

    /// Makes a draft of a step. If it has steps of its own, they belong to a process of their own,
    /// which is returned.
    fn add_step(
        &mut self,
        node: Node<'a, 'i>,
        definition: usize,
    ) -> Result<Option<(Node<'a, 'i>, usize)>, ImportError> {
        let name = node.tag_name().name();
        let Some((kind, way)) = step(name) else {
            return Ok(None);
        };
        let place = self.add_draft(node, kind)?;
        self.set_name(node, place, None);
        let field = match kind {
            "process-activity" => "activity_type",
            "decision-point" => "gateway_kind",
            "process-event" => "event_position",
            _ => "exception_kind",
        };
        if let Some(draft) = self.found.drafts.get_mut(place) {
            draft.set(field, json!(way));
        }
        if kind == "process-event" || kind == "process-exception" {
            self.add_event_kind(node, place);
        }
        if way == "not-stated" && !is_own(node) {
            let what =
                "The file does not say how this work is done, so `activity_type` is `not-stated`";
            self.otherwise(what, node);
        }
        if name == "complexGateway" {
            let what =
                "The rule of a complex gateway is not read. It stands as an inclusive decision";
            self.otherwise(what, node);
        }
        self.add_texts(node, place);
        self.link(definition, "has-element", place);
        if !matches!(name, "subProcess" | "adHocSubProcess" | "transaction") {
            return Ok(None);
        }
        Ok(Some((node, self.add_inner(place))))
    }

    /// The process that a step holds in itself.
    fn add_inner(&mut self, of: usize) -> usize {
        let place = self.found.drafts.len();
        let outer = self.found.drafts.get(of);
        let (id, name) = outer.map_or(("", ""), |outer| (outer.id.as_str(), outer.name()));
        let id = self.free(&format!("{id}_process"));
        let mut inner = Draft {
            urn: format!("urn:mif:{}", uuid(&json!([self.digest, id, "inner"]))),
            id,
            kind: "process-definition",
            entity: Map::new(),
            links: Vec::new(),
        };
        inner.set("name", json!(name));
        self.found.drafts.push(inner);
        self.define(place);
        self.link(of, "decomposed-as", place);
        place
    }

    fn link(&mut self, from: usize, kind: &'static str, to: usize) {
        let to = self.found.drafts.get(to).map(|to| to.urn.clone());
        if let (Some(from), Some(to)) = (self.found.drafts.get_mut(from), to) {
            from.link(kind, &to);
        }
    }

    /// Puts the documentation of an element into the field that is for it.
    fn add_texts(&mut self, node: Node<'a, 'i>, place: usize) {
        for part in named(node, "documentation") {
            self.seen.insert(part.id());
            let text = text_of(part);
            if text.trim().is_empty() {
                continue;
            }
            // In our own files, the `id` of a text says what it is
            let id = part.attribute("id").filter(|_| is_own(node));
            let what = id.and_then(|id| id.strip_prefix(node.attribute("id")?)?.strip_prefix('_'));
            self.add_text(node, place, what.unwrap_or_default(), &text);
        }
    }

    fn add_text(&mut self, node: Node<'_, '_>, place: usize, what: &str, text: &str) {
        let Some(draft) = self.found.drafts.get_mut(place) else {
            return;
        };
        if what.starts_with("exception_") {
            let what = "A text about an exception that is not drawn";
            self.leave(what, node);
        } else if what == "retired" {
            let what = "That the record of a step was retired. Every new record is a draft";
            self.leave(what, node);
        } else if what.starts_with("instruction_") {
            draft.add("instructions", json!(text));
        } else if matches!(what, "purpose" | "question" | "timing" | "handling") {
            draft.set(what, json!(text));
        } else {
            let text = text.trim();
            match draft.kind {
                "process-definition" => draft.tell("purpose", text),
                "process-activity" => draft.add("instructions", json!(text)),
                "decision-point" => draft.tell("question", text),
                "process-exception" => draft.tell("handling", text),
                _ => self.leave("The documentation of a lane or an event", node),
            }
        }
    }

    fn add_event_kind(&mut self, node: Node<'a, 'i>, place: usize) {
        let is_exception = node.tag_name().name() == "boundaryEvent";
        if node.attribute("cancelActivity") == Some("false") {
            let what =
                "It goes on beside its activity, and does not stop it. The records cannot say that";
            self.otherwise(what, node);
        }
        let mut all = children(node);
        let kind = all.find(|one| one.tag_name().name().ends_with("EventDefinition"));
        let name = kind.map_or("", |kind| kind.tag_name().name());
        let known = match name {
            "messageEventDefinition" => "message",
            "timerEventDefinition" => "timer",
            "conditionalEventDefinition" => "condition",
            "signalEventDefinition" => "signal",
            "errorEventDefinition" => "error",
            _ => "none",
        };
        if let Some(kind) = kind {
            self.seen.insert(kind.id());
            self.add_moment(node, kind, place);
        }
        if is_exception {
            let what = match known {
                "condition" => return,
                "timer" => {
                    "A timer at the border of an activity. The records know only the condition, so its time stands in `detected_when`"
                },
                _ => {
                    "The kind of this event at the border of an activity is not one that the records know"
                },
            };
            self.otherwise(what, node);
            return;
        }
        if known == "none" && kind.is_some() {
            let what = "This kind of event is not one that the records know, so it has none";
            self.otherwise(what, node);
        }
        if let Some(draft) = self.found.drafts.get_mut(place) {
            draft.set("event_kind", json!(known));
        }
    }

    /// When an event happens: its time, or its condition.
    fn add_moment(&mut self, node: Node<'a, 'i>, kind: Node<'a, 'i>, place: usize) {
        let is_moment = |one: &Node<'_, '_>| {
            matches!(
                one.tag_name().name(),
                "timeDate" | "timeDuration" | "timeCycle" | "condition"
            )
        };
        let Some(moment) = children(kind).find(is_moment) else {
            return;
        };
        self.seen.insert(moment.id());
        let text = text_of(moment);
        let Some(draft) = self.found.drafts.get_mut(place) else {
            return;
        };
        // Our own files repeat the name if the record states no condition
        if text.trim().is_empty() || text == draft.name() {
            return;
        }
        if draft.kind == "process-exception" {
            draft.set("detected_when", json!(text));
        } else if moment.tag_name().name() == "condition" {
            self.leave("The condition of an event", node);
        } else {
            draft.set("timing", json!(text.trim()));
        }
    }

    /// Adds the links between the steps of a process, which all have a draft now.
    fn connect(&mut self, scope: Node<'a, 'i>) {
        let flows: Vec<_> = named(scope, "sequenceFlow").collect();
        let count = |end: &str, node: Node<'_, '_>| {
            let id = node.attribute("id");
            let flows = flows.iter().filter_map(|flow| flow.attribute(end));
            flows.filter(|to| Some(reference(to)) == id).count()
        };
        for node in children(scope) {
            let Some(place) = node.attribute("id").and_then(|id| self.place(id)) else {
                continue;
            };
            let ends = ["targetRef", "sourceRef"].map(|end| count(end, node));
            match self.draft(node).map_or("", |draft| draft.kind) {
                "decision-point" => self.set_direction(node, place, ends),
                "process-exception" => self.attach(node, place),
                "process-activity" => self.call(node, place),
                _ => {},
            }
            self.set_performer(node, place);
            if ends[1] > 1 && !node.tag_name().name().ends_with("Gateway") {
                let what = "Several flows leave it without a gateway, so all of them are taken";
                self.otherwise(what, node);
            }
        }
        for flow in flows {
            self.add_flow(flow);
        }
    }

    fn set_direction(&mut self, node: Node<'_, '_>, place: usize, [into, out]: [usize; 2]) {
        let given = node.attribute((MIF, "direction"));
        let given = given.filter(|to| matches!(*to, "split" | "join"));
        let direction = given.unwrap_or(if out > 1 { "split" } else { "join" });
        if given.is_none() && into > 1 && out > 1 {
            let what = "Several flows lead to it and several leave it. It stands as a split";
            self.otherwise(what, node);
        } else if given.is_none() && into < 2 && out < 2 {
            let what = "It neither splits nor joins the flow. It stands as a join";
            self.otherwise(what, node);
        }
        if let Some(draft) = self.found.drafts.get_mut(place) {
            draft.set("direction", json!(direction));
        }
    }

    fn attach(&mut self, node: Node<'_, '_>, place: usize) {
        let host = node.attribute("attachedToRef");
        if let Some(host) = host.and_then(|host| self.place(host)) {
            self.link(place, "exception-of", host);
        } else {
            self.leave(
                "That an event is at the border of something not in the file",
                node,
            );
        }
    }

    fn call(&mut self, node: Node<'_, '_>, place: usize) {
        let Some(called) = node.attribute("calledElement") else {
            return;
        };
        let known = node.attribute((MIF, "called"));
        let draft = self.found.drafts.get_mut(place);
        if let (Some(draft), Some(urn)) = (draft, known) {
            draft.link("decomposed-as", urn);
        } else if let Some(process) = self.place(called) {
            self.link(place, "decomposed-as", process);
        } else {
            self.leave("The call of a process that is not in the file", node);
        }
    }

    fn set_performer(&mut self, node: Node<'_, '_>, place: usize) {
        let lane = node
            .attribute("id")
            .and_then(|id| self.lanes.get(id))
            .copied();
        let Some((lane, by)) = lane.and_then(|lane| Some((lane, self.found.drafts.get(lane)?)))
        else {
            return;
        };
        match self.draft(node).map_or("", |draft| draft.kind) {
            "process-activity" => self.link(place, "activity-performed-by", lane),
            "decision-point" if by.kind == "role" => self.link(place, "decided-by", lane),
            "decision-point" => {
                self.leave("The lane of a decision, if it is no role", node);
            },
            "process-event" => {
                let what =
                    "The lane of an event. Only work and decisions have somebody who does them";
                self.leave(what, node);
            },
            _ => {},
        }
    }

    fn add_flow(&mut self, flow: Node<'a, 'i>) {
        self.seen.insert(flow.id());
        let end = |name| flow.attribute(name).and_then(|id| self.place(id));
        let (Some(from), Some(to)) = (end("sourceRef"), end("targetRef")) else {
            self.leave("A flow from or to something that is no step", flow);
            return;
        };
        self.found.flows += 1;
        let outcome = self.outcome(flow, to);
        let drafts = &self.found.drafts;
        let kind = |place: usize| drafts.get(place).map_or("", |one| one.kind);
        match (kind(from), kind(to)) {
            ("process-exception", "process-activity") => {
                self.link(from, "handled-by-activity", to);
            },
            ("process-exception", _) => {
                let what = "A flow from an exception to something that is no activity";
                self.leave(what, flow);
            },
            _ => self.link(from, "followed-by", to),
        }
        let source = self.found.drafts.get_mut(from);
        if let Some(split) = source.filter(|source| source.is_split()) {
            split.add("outcomes", outcome);
            return;
        }
        let is_plain = outcome.as_object().is_none_or(|outcome| {
            !outcome.contains_key("condition") && !outcome.contains_key("test")
        });
        if !is_plain || flow.attribute("name").is_some_and(|name| !name.is_empty()) {
            let what = "The name or the condition of a flow that does not leave a split";
            self.leave(what, flow);
        }
    }

    /// The flow as an outcome of the decision that it leaves.
    fn outcome(&mut self, flow: Node<'a, 'i>, to: usize) -> Value {
        let from = flow.attribute("sourceRef").and_then(|id| self.place(id));
        let is_split = from.and_then(|from| self.found.drafts.get(from));
        let is_split = is_split.is_some_and(Draft::is_split);
        let mut outcome = Map::new();
        let to = self.found.drafts.get(to);
        let (target, next) = to.map_or(("", ""), |to| (to.id.as_str(), to.name()));
        outcome.insert("target_id".to_owned(), json!(target));
        let label = flow
            .attribute("name")
            .filter(|name| !name.trim().is_empty());
        outcome.insert("label".to_owned(), json!(label.unwrap_or(next)));
        if label.is_none() && is_split {
            let what =
                "The flow has no name, so the name of the next step is the label of the outcome";
            self.otherwise(what, flow);
        }
        let texts = named(flow, "documentation").map(|part| {
            self.seen.insert(part.id());
            text_of(part)
        });
        let texts: Vec<String> = texts.filter(|text| !text.trim().is_empty()).collect();
        if !texts.is_empty() {
            outcome.insert("condition".to_owned(), json!(texts.join("\n\n")));
        }
        if let Some(expression) = named(flow, "conditionExpression").next() {
            self.add_expression(flow, expression, &mut outcome, is_split);
        }
        if is_default(flow) {
            outcome.insert("is_default".to_owned(), json!(true));
        }
        Value::Object(outcome)
    }

    /// Puts the expression into the test of the outcome, or else into its condition.
    fn add_expression(
        &mut self,
        flow: Node<'a, 'i>,
        expression: Node<'a, 'i>,
        outcome: &mut Map<String, Value>,
        is_split: bool,
    ) {
        self.seen.insert(expression.id());
        let language = expression.attribute("language").unwrap_or(self.language);
        let given = text_of(expression);
        let test = feel::test(&given).filter(|_| language.ends_with("/FEEL/"));
        if let Some(test) = test {
            outcome.insert("test".to_owned(), test);
            return;
        }
        if outcome.contains_key("condition") || given.trim().is_empty() {
            self.leave("The expression of a flow that also has a text", flow);
            return;
        }
        outcome.insert("condition".to_owned(), json!(given.trim()));
        if is_split {
            let what =
                "The condition is in no language that is read here, so it is text and not a `test`";
            self.otherwise(what, flow);
        }
    }

    /// Names everything that was not read: elements, and attributes of those that were.
    fn name_the_rest(&mut self, root: Node<'a, 'i>) {
        let mut open = vec![root];
        while let Some(node) = open.pop() {
            self.name_attributes(node);
            let inner = node.children().filter(Node::is_element);
            let inner = inner.filter(|one| one.tag_name().namespace() != Some(DRAWING));
            let (seen, rest): (Vec<_>, Vec<_>) =
                inner.partition(|one| self.seen.contains(&one.id()));
            open.extend(seen);
            let is_known =
                |one: &Node<'_, '_>| is_bpmn(*one) && KNOWN.contains(&one.tag_name().name());
            for one in rest.into_iter().filter(|one| !is_known(one)) {
                self.leave(
                    &format!("Elements of the type {}", one.tag_name().name()),
                    one,
                );
            }
        }
    }

    fn name_attributes(&mut self, node: Node<'a, 'i>) {
        let of = node.tag_name().name();
        for one in node.attributes() {
            let (name, space) = (one.name(), one.namespace());
            // Only a gateway has a draft that can say which flow is the usual one
            let is_read = READ.contains(&name) && (name != "default" || of.ends_with("Gateway"));
            let is_usual = USUAL.contains(&(name, one.value())) || is_read;
            if space == Some(MIF) || space == Some(XSI) || (space.is_none() && is_usual) {
                continue;
            }
            self.leave(&format!("The attribute `{name}` of a {of}"), node);
        }
    }
}
