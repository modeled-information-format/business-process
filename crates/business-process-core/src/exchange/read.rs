//! Reads a BPMN file, also one that another tool wrote, into drafts of records.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use roxmltree::{Document, Node, NodeId};
use serde_json::{Map, Value, json};

use super::feel;
use super::ids::{Ids, name as name_of};
use super::import::ImportError;
use crate::log::record::uuid;

pub(super) mod work;

const BPMN: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const DRAWING: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
/// The attributes that `export-bpmn` writes beside those of BPMN.
const MIF: &str = "urn:mif:business-process";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// Elements that say the same as others, or that are read with the element around them.
const KNOWN: [&str; 5] = [
    "incoming",
    "outgoing",
    "flowNodeRef",
    "inputSet",
    "outputSet",
];

/// Whether an attribute of this element is read, or says nothing about the work.
fn is_read(of: &str, name: &str) -> bool {
    match name {
        "id" => true,
        "name" => {
            let others = [
                "process",
                "participant",
                "lane",
                "sequenceFlow",
                "resource",
                "dataOutput",
                "dataObject",
                "dataObjectReference",
            ];
            step(of).is_some() || others.contains(&of)
        },
        "targetNamespace" | "exporter" | "exporterVersion" | "expressionLanguage"
        | "typeLanguage" => of == "definitions",
        "processRef" => of == "participant",
        "dataObjectRef" => of == "dataObjectReference",
        "isExecutable" => of == "process",
        "sourceRef" | "targetRef" => of == "sequenceFlow",
        "attachedToRef" | "cancelActivity" => of == "boundaryEvent",
        "calledElement" => of == "callActivity",
        "gatewayDirection" => of.ends_with("Gateway"),
        "language" => of == "conditionExpression",
        _ => false,
    }
}

/// How many bytes a name or an `id` may have. Each stands in many records, so a small file could
/// otherwise fill the memory.
pub(super) const LONGEST: usize = 2000;
/// The name that the export gives to the lane of steps whose performer is not known.
pub(super) const NOBODY: &str = "Not stated";
/// The types of record that a flow can leave. It leads to one of the first three.
const STEPS: [&str; 4] = [
    "process-activity",
    "decision-point",
    "process-event",
    "process-exception",
];
/// What BPMN takes an attribute to be if it is missing. Written out, it says nothing new.
const USUAL: [(&str, &str); 13] = [
    ("isCollection", "false"),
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

    /// Adds a text to a field that can have one only.
    fn tell(&mut self, field: &str, text: &str) {
        let known = self.entity.entry(field).or_insert_with(|| json!(""));
        if let Value::String(known) = known {
            if !known.is_empty() {
                known.push_str("\n\n");
            }
            known.push_str(text);
        }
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

    fn has_default(&self) -> bool {
        let outcomes = self.entity.get("outcomes").and_then(Value::as_array);
        let mut outcomes = outcomes.into_iter().flatten();
        outcomes.any(|one| one["is_default"] == true)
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
    /// How many drafts are of somebody whom only a step names.
    pub(super) performers: usize,
    pub(super) results: usize,
}

struct Reader<'a, 'i> {
    digest: &'a str,
    /// The language of an expression that names none.
    language: &'a str,
    found: Found,
    /// The elements of BPMN by their `id`.
    nodes: HashMap<&'a str, Node<'a, 'i>>,
    /// The place of the draft of each element that has one.
    of: HashMap<NodeId, usize>,
    /// The lane of each step.
    lanes: HashMap<NodeId, usize>,
    /// The roles and systems with each name.
    people: HashMap<String, Vec<usize>>,
    /// The record that the file names for each lane or resource, also if that is a copy.
    records: HashMap<usize, &'a str>,
    /// The steps that name their own performer.
    performed: HashSet<NodeId>,
    /// The pools, by the process that they show.
    pools: HashMap<&'a str, Node<'a, 'i>>,
    seen: HashSet<NodeId>,
    /// The records that several elements name, because somebody copied one in another tool, each
    /// with the element that keeps it.
    copied: HashMap<&'a str, NodeId>,
    /// The event at a border that keeps each record of an exception.
    borders: HashMap<&'a str, Node<'a, 'i>>,
    /// The `entity_id` of every draft.
    entities: Ids,
    /// The place of the draft with each address.
    urns: HashMap<String, usize>,
    links: HashSet<(usize, &'static str, String)>,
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
    let id = node.ancestors().find_map(|one| plain(one, "id"));
    id.unwrap_or_else(|| node.tag_name().name()).to_owned()
}

/// An attribute of BPMN itself. Other tools may add one with the same name in a namespace of theirs.
fn plain<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let mut all = node.attributes();
    let one = all.find(|one| one.namespace().is_none() && one.name() == name)?;
    Some(one.value())
}

/// The value of an attribute, if it says anything.
fn stated<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    plain(node, name).filter(|text| !text.trim().is_empty())
}

/// An attribute with the address of a record. Nothing else may come into the text of a record.
fn address<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let is_plain = |sign: char| sign.is_alphanumeric() || matches!(sign, '.' | '_' | ':' | '-');
    let id = node.attribute((MIF, name))?.strip_prefix("urn:mif:")?;
    let is_right = !id.is_empty() && !id.starts_with("urn:") && id.chars().all(is_plain);
    node.attribute((MIF, name)).filter(|_| is_right)
}

/// Whether the export wrote this text as the condition of a flow.
fn is_condition(text: Node<'_, '_>) -> bool {
    let end = plain(text, "id").and_then(|id| id.rsplit_once("_condition"));
    end.is_some_and(|(_, number)| {
        let number = number.strip_prefix('_').unwrap_or(number);
        number.chars().all(|sign| sign.is_ascii_digit())
    })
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

/// Whether the element has the `id` that the export gave it.
fn is_original(node: Node<'_, '_>) -> bool {
    let entity = node.attribute((MIF, "entity")).map(name_of);
    let id = plain(node, "id").unwrap_or_default();
    entity.is_some_and(|entity| id == entity || id.strip_prefix("lane_") == Some(&entity))
}

/// What an event at a border says: its name, its texts, and when it happens.
fn said(node: Node<'_, '_>) -> Vec<String> {
    let name = plain(node, "name").unwrap_or_default().to_owned();
    let stops = plain(node, "cancelActivity").unwrap_or("true").to_owned();
    let inner = node.descendants().filter(|one| {
        let name = one.tag_name().name();
        is_bpmn(*one) && !matches!(name, "boundaryEvent" | "incoming" | "outgoing")
    });
    let inner = inner.map(|one| {
        let own = one
            .children()
            .filter_map(|part| part.text().filter(|_| part.is_text()));
        let own: String = own.collect();
        format!("{} {}", one.tag_name().name(), own.trim())
    });
    [name, stops].into_iter().chain(inner).collect()
}

/// The records that several elements name, each with the element that keeps it: the one with the
/// `id` that the export gave it, or else the first. Events at a border do not count: the export draws
/// an exception of two activities at both.
fn copied<'a>(root: Node<'a, '_>) -> HashMap<&'a str, NodeId> {
    let mut all: HashMap<&str, Vec<Node<'_, '_>>> = HashMap::new();
    for node in root.descendants() {
        let name = node.tag_name().name();
        let is_read = matches!(name, "process" | "lane") || step(name).is_some();
        if let Some(record) = address(node, "record")
            && is_bpmn(node)
            && is_read
            && name != "boundaryEvent"
        {
            all.entry(record).or_default().push(node);
        }
    }
    let several = all.into_iter().filter(|(_, nodes)| nodes.len() > 1);
    several
        .filter_map(|(record, nodes)| {
            let kept = nodes
                .iter()
                .find(|node| is_original(**node))
                .or_else(|| nodes.first())?;
            Some((record, kept.id()))
        })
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
    for node in root.descendants().filter(|node| is_bpmn(*node)) {
        let mut names = node.attributes();
        if names.any(|one| one.value().len() > LONGEST) {
            return Err(ImportError::Long {
                id: id_of(node).chars().take(60).collect(),
            });
        }
    }
    let mut reader = Reader {
        digest,
        language: plain(root, "expressionLanguage").unwrap_or_default(),
        found: Found::default(),
        nodes: HashMap::new(),
        of: HashMap::new(),
        lanes: HashMap::new(),
        people: HashMap::new(),
        records: HashMap::new(),
        performed: HashSet::new(),
        pools: HashMap::new(),
        seen: HashSet::from([root.id()]),
        copied: copied(root),
        borders: HashMap::new(),
        entities: Ids::default(),
        urns: HashMap::new(),
        links: HashSet::new(),
    };
    for node in root.descendants().filter(|node| is_bpmn(*node)) {
        if let Some(id) = stated(node, "id") {
            reader.nodes.entry(id).or_insert(node);
        }
        if work::is_performer(node) {
            reader.performed.extend(node.parent().map(|of| of.id()));
        }
    }
    reader.find_borders(root);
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
        reader.connect(*scope)?;
    }
    reader.name_unused_pools();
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
        self.found.drafts.get(*self.of.get(&node.id())?)
    }

    /// The `id` that a reference means. Tools may put a prefix before it.
    fn target<'t>(&self, text: &'t str) -> &'t str {
        let short = text.rsplit_once(':').map_or(text, |(_, name)| name);
        if self.nodes.contains_key(text) {
            text
        } else {
            short
        }
    }

    /// The place of the draft of the element that is meant, if it is of one of these types.
    fn place(&self, text: &str, kinds: &[&str]) -> Option<usize> {
        let node = self.nodes.get(self.target(text))?;
        let place = *self.of.get(&node.id())?;
        let draft = self.found.drafts.get(place)?;
        kinds.contains(&draft.kind).then_some(place)
    }

    /// Makes a draft of an element. If the file names the record that it comes from, that one returns.
    fn add_draft(&mut self, node: Node<'a, 'i>, kind: &'static str) -> Result<usize, ImportError> {
        self.seen.insert(node.id());
        let place = self.found.drafts.len();
        let given = stated(node, "id");
        if let Some(id) = given
            && self
                .nodes
                .get(id)
                .is_some_and(|first| first.id() != node.id())
        {
            return Err(ImportError::Again { id: id.to_owned() });
        }
        let mut id = given.map_or_else(
            || format!("{}_{place}", node.tag_name().name()),
            str::to_owned,
        );
        while given.is_none() && self.nodes.contains_key(id.as_str()) {
            id.push('_');
        }
        let record = address(node, "record");
        if record.is_none() && is_own(node) {
            self.leave(
                "The attribute `mif:record`, which holds no address of a record",
                node,
            );
        }
        let is_border = node.tag_name().name() == "boundaryEvent";
        let same = record.filter(|record| is_border && self.is_same_border(node, record));
        let same = same.and_then(|record| self.urns.get(record)).copied();
        if let Some(same) = same.filter(|same| self.is_exception(*same)) {
            self.of.insert(node.id(), same);
            return Ok(same);
        }
        let entity = node.attribute((MIF, "entity"));
        let entity = entity
            .filter(|entity| !entity.trim().is_empty())
            .unwrap_or(&id);
        let is_copy = record.is_some_and(|record| {
            let kept = self.copied.get(record);
            let is_kept = if is_border {
                self.is_same_border(node, record)
            } else {
                kept.is_none_or(|kept| *kept == node.id())
            };
            !is_kept || self.urns.contains_key(record) || self.entities.has(entity)
        });
        if is_copy {
            let what =
                "It names the record of another element, as a copy does, so it is a new record";
            self.otherwise(what, node);
        }
        let urn = record.filter(|_| !is_copy).map_or_else(
            || format!("urn:mif:{}", uuid(&json!([self.digest, id]))),
            str::to_owned,
        );
        let entity = if is_copy { &id } else { entity };
        self.urns.insert(urn.clone(), place);
        self.found.drafts.push(Draft {
            id: self.entities.free(entity),
            urn,
            kind,
            entity: Map::new(),
            links: Vec::new(),
        });
        self.of.insert(node.id(), place);
        Ok(place)
    }

    fn is_exception(&self, place: usize) -> bool {
        let draft = self.found.drafts.get(place);
        draft.is_some_and(|draft| draft.kind == "process-exception")
    }

    /// Whether an event is at the border of a step that somebody copied.
    fn is_on_copy(&self, event: Node<'a, 'i>) -> bool {
        let host = plain(event, "attachedToRef").and_then(|host| self.nodes.get(self.target(host)));
        host.is_some_and(|host| {
            let kept = address(*host, "record").and_then(|of| self.copied.get(of));
            kept.is_some_and(|kept| *kept != host.id())
        })
    }

    /// Chooses which event at a border keeps the record that it names: best one that is not at a copy
    /// of a step, and that has the `id` from the export.
    fn find_borders(&mut self, root: Node<'a, 'i>) {
        let mut best: HashMap<&str, (bool, bool)> = HashMap::new();
        for node in root.descendants() {
            if node.tag_name().name() != "boundaryEvent" || !is_bpmn(node) {
                continue;
            }
            let Some(record) = address(node, "record") else {
                continue;
            };
            let rank = (!self.is_on_copy(node), is_original(node));
            if best.get(record).is_none_or(|best| rank > *best) {
                best.insert(record, rank);
                self.borders.insert(record, node);
            }
        }
    }

    /// Whether this is the event that keeps the record, or the same exception at another activity: the
    /// export draws an exception of two activities at both.
    fn is_same_border(&self, node: Node<'a, 'i>, record: &str) -> bool {
        self.borders.get(record).is_some_and(|kept| {
            kept.id() == node.id() || (!self.is_on_copy(node) && said(*kept) == said(node))
        })
    }

    fn set_name(&mut self, node: Node<'_, '_>, place: usize, other: Option<&str>) {
        let given = stated(node, "name").or(other).map(str::to_owned);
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
        let Some(process) = stated(pool, "processRef") else {
            self.leave("A pool without a process", pool);
            return;
        };
        let process = self.target(process);
        if self.pools.contains_key(process) {
            self.leave("Another pool of the same process", pool);
        } else {
            self.pools.insert(process, pool);
        }
    }

    fn name_unused_pools(&mut self) {
        let pools: Vec<_> = self
            .pools
            .iter()
            .map(|(process, pool)| (*process, *pool))
            .collect();
        for (process, pool) in pools {
            if self.place(process, &["process-definition"]).is_none() {
                self.leave("A pool whose process is not in the file", pool);
            }
        }
    }

    fn add_process(&mut self, node: Node<'a, 'i>) -> Result<usize, ImportError> {
        let place = self.add_draft(node, "process-definition")?;
        let pool = plain(node, "id").and_then(|id| self.pools.get(id));
        let pool = pool
            .copied()
            .and_then(|pool| Some((pool, stated(pool, "name")?)));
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

    fn add_lane(&mut self, node: Node<'a, 'i>) -> Result<(), ImportError> {
        if named(node, "childLaneSet").next().is_some() {
            self.leave("That a lane is a part of another one", node);
        }
        let is_nobody = node.attribute((MIF, "type")) == Some("nobody");
        if is_nobody && plain(node, "name") == Some(NOBODY) {
            self.seen.insert(node.id());
            return Ok(());
        }
        let place = self.add_person(node)?;
        for part in named(node, "flowNodeRef") {
            let id = text_of(part);
            let member = self.nodes.get(self.target(id.trim())).copied();
            if let Some(member) = member.filter(|one| step(one.tag_name().name()).is_some()) {
                self.lanes.insert(member.id(), place);
            } else {
                self.leave(
                    "That a lane holds something that is no step of the file",
                    node,
                );
            }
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
        let known = self.found.drafts.len();
        let place = self.add_draft(node, kind)?;
        if place < known {
            // It says the same as the event at the other activity
            let parts = node.descendants().filter(|one| is_bpmn(*one));
            self.seen.extend(parts.map(|one| one.id()));
            return Ok(None);
        }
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
        self.note_type(node);
        self.add_texts(node, place);
        self.link(definition, "has-element", place);
        if !matches!(name, "subProcess" | "adHocSubProcess" | "transaction") {
            return Ok(None);
        }
        Ok(Some((node, self.add_inner(place))))
    }

    /// Notes what the type of the element says and the records do not.
    fn note_type(&mut self, node: Node<'_, '_>) {
        let name = node.tag_name().name();
        let mut parts = children(node);
        let has_kind = parts.any(|one| one.tag_name().name().ends_with("EventDefinition"));
        let what = match name {
            "complexGateway" => {
                "The rule of a complex gateway is not read. It stands as an inclusive decision"
            },
            "sendTask" => "That this work is to send a message",
            "receiveTask" => "That this work is to wait for a message",
            "scriptTask" => "That a script does this work. It stands as the work of a system",
            "transaction" => "That the steps in it are done together or not at all",
            "adHocSubProcess" => "That the steps in it can be done in any order",
            "intermediateCatchEvent" if has_kind && !is_own(node) => {
                "That the process waits for this event, and does not cause it"
            },
            "intermediateThrowEvent" if has_kind && !is_own(node) => {
                "That the process causes this event, and does not wait for it"
            },
            _ => return,
        };
        if name == "complexGateway" {
            self.otherwise(what, node);
        } else {
            self.leave(what, node);
        }
    }

    /// The process that a step holds in itself.
    fn add_inner(&mut self, of: usize) -> usize {
        let place = self.found.drafts.len();
        let outer = self.found.drafts.get(of);
        let (id, name) = outer.map_or(("", ""), |outer| (outer.id.as_str(), outer.name()));
        let id = format!("{id}_process");
        let name = name.to_owned();
        let id = self.entities.free(&id);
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
        if let Some(to) = self.found.drafts.get(to).map(|to| to.urn.clone()) {
            self.link_to(from, kind, to);
        }
    }

    fn link_to(&mut self, from: usize, kind: &'static str, to: String) {
        let is_new = self.links.insert((from, kind, to.clone()));
        if let Some(from) = self.found.drafts.get_mut(from).filter(|_| is_new) {
            from.links.push((kind, to));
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
            let id = plain(part, "id").filter(|_| is_own(node));
            let what = id.and_then(|id| id.strip_prefix(plain(node, "id")?)?.strip_prefix('_'));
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
            draft.tell(what, text);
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
        if plain(node, "cancelActivity") == Some("false") {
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
        // Our own files say so if the name stands there because the record states no condition
        let stands_for = moment.attribute((MIF, "stands-for"));
        if text.trim().is_empty() || stands_for == Some(text.as_str()) {
            return;
        }
        if draft.kind == "process-exception" {
            let text = if is_own(node) { &text } else { text.trim() };
            draft.set("detected_when", json!(text));
        } else if moment.tag_name().name() == "condition" {
            self.leave("The condition of an event", node);
        } else {
            draft.set("timing", json!(text.trim()));
        }
    }

    /// Adds the links between the steps of a process, which all have a draft now.
    fn connect(&mut self, scope: Node<'a, 'i>) -> Result<(), ImportError> {
        let flows: Vec<_> = named(scope, "sequenceFlow").collect();
        // How many flows lead to each step and leave it, and the steps that some leave on a condition
        let mut ends: HashMap<usize, [usize; 2]> = HashMap::new();
        let mut chosen = HashSet::new();
        for flow in &flows {
            let Some([from, to]) = self.ends(*flow) else {
                continue;
            };
            ends.entry(to).or_default()[0] += 1;
            ends.entry(from).or_default()[1] += 1;
            let mut conditions = named(*flow, "conditionExpression");
            if conditions.any(|one| !text_of(one).trim().is_empty()) {
                chosen.insert(from);
            }
        }
        for node in children(scope) {
            let Some(place) = self.of.get(&node.id()).copied() else {
                continue;
            };
            let ends = ends.get(&place).copied().unwrap_or_default();
            match self.draft(node).map_or("", |draft| draft.kind) {
                "decision-point" => self.set_direction(node, place, ends),
                "process-exception" => self.attach(node, place),
                "process-activity" => self.call(node, place),
                _ => {},
            }
            self.set_performer(node, place);
            if self
                .draft(node)
                .is_some_and(|draft| draft.kind == "process-activity")
            {
                self.add_performers(node, place)?;
                self.add_results(node, place);
            }
            if !self.lanes.contains_key(&node.id()) {
                self.inherit_lane(node, place);
            }
            if ends[1] > 1 && !node.tag_name().name().ends_with("Gateway") {
                self.note_flows(node, chosen.contains(&place));
            }
        }
        for flow in flows {
            self.add_flow(flow);
        }
        Ok(())
    }

    /// Notes that several flows leave a step without a gateway.
    fn note_flows(&mut self, node: Node<'_, '_>, has_condition: bool) {
        let what = if has_condition || stated(node, "default").is_some() {
            "Several flows leave it without a gateway, some only on a condition. The records name every next step, and not when each is taken"
        } else {
            "Several flows leave it without a gateway, so all of them are taken"
        };
        self.otherwise(what, node);
    }

    /// The steps that a flow leaves and leads to, if both are in the file.
    fn ends(&self, flow: Node<'a, 'i>) -> Option<[usize; 2]> {
        let from = self.place(plain(flow, "sourceRef")?, &STEPS)?;
        let to = self.place(plain(flow, "targetRef")?, &STEPS[..3])?;
        Some([from, to])
    }

    fn set_direction(&mut self, node: Node<'_, '_>, place: usize, [into, out]: [usize; 2]) {
        let drawn = match (into, out) {
            (2.., 2..) => "Mixed",
            (2.., _) => "Converging",
            (_, 2..) => "Diverging",
            _ => "Unspecified",
        };
        let stated = plain(node, "gatewayDirection").unwrap_or("Unspecified");
        let given = node.attribute((MIF, "direction"));
        let given = given.filter(|to| matches!(*to, "split" | "join"));
        // The export wrote both. If the flows have changed since, only they count
        let kept = given.filter(|_| stated == drawn);
        let direction = kept.unwrap_or(if out > 1 { "split" } else { "join" });
        if kept.is_none() && drawn == "Mixed" {
            let what = "Several flows lead to it and several leave it. It stands as a split";
            self.otherwise(what, node);
        } else if kept.is_none() && drawn == "Unspecified" {
            let what = "It neither splits nor joins the flow. It stands as a join";
            self.otherwise(what, node);
        }
        if stated != drawn && (given.is_some() || stated != "Unspecified") {
            let what =
                "Its flows do not fit the direction that the file states for it. The flows count";
            self.otherwise(what, node);
        }
        if let Some(draft) = self.found.drafts.get_mut(place) {
            draft.set("direction", json!(direction));
        }
    }

    fn attach(&mut self, node: Node<'a, 'i>, place: usize) {
        let host = plain(node, "attachedToRef");
        if let Some(host) = host.and_then(|host| self.place(host, &["process-activity"])) {
            self.link(place, "exception-of", host);
        } else {
            self.leave(
                "That an event is at the border of something not in the file",
                node,
            );
        }
    }

    fn call(&mut self, node: Node<'a, 'i>, place: usize) {
        let called = stated(node, "calledElement");
        let process = called.and_then(|called| self.place(called, &["process-definition"]));
        if let Some(process) = process {
            self.link(place, "decomposed-as", process);
        } else if let Some(urn) = address(node, "called") {
            self.link_to(place, "decomposed-as", urn.to_owned());
            let what = "The process that it calls is not in the file. The link is that of `mif:called`, also if somebody has changed `calledElement`";
            self.otherwise(what, node);
        } else if called.is_some() {
            self.leave("The call of a process that is not in the file", node);
        }
    }

    fn set_performer(&mut self, node: Node<'_, '_>, place: usize) {
        let lane = self.lanes.get(&node.id()).copied();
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
        let Some([from, to]) = self.ends(flow) else {
            self.leave("A flow from or to something that is no step", flow);
            return;
        };
        self.found.flows += 1;
        let outcome = self.outcome(flow, [from, to]);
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
        if !is_plain || plain(flow, "name").is_some_and(|name| !name.is_empty()) {
            let what = "The name or the condition of a flow that does not leave a split";
            self.leave(what, flow);
        }
    }

    /// The flow as an outcome of the decision that it leaves.
    fn outcome(&mut self, flow: Node<'a, 'i>, [from, to]: [usize; 2]) -> Value {
        let is_split = self.found.drafts.get(from).is_some_and(Draft::is_split);
        let mut outcome = Map::new();
        let to = self.found.drafts.get(to);
        let (target, next) = to.map_or(("", ""), |to| (to.id.as_str(), to.name()));
        outcome.insert("target_id".to_owned(), json!(target));
        let label = plain(flow, "name").filter(|name| !name.trim().is_empty());
        outcome.insert("label".to_owned(), json!(label.unwrap_or(next)));
        if label.is_none() && is_split {
            let what =
                "The flow has no name, so the name of the next step is the label of the outcome";
            self.otherwise(what, flow);
        }
        let mut texts = Vec::new();
        for part in named(flow, "documentation") {
            self.seen.insert(part.id());
            let text = text_of(part);
            if text.trim().is_empty() {
                continue;
            }
            if is_condition(part) {
                texts.push(text);
            } else {
                self.leave("The documentation of a flow", flow);
            }
        }
        if !texts.is_empty() {
            outcome.insert("condition".to_owned(), json!(texts.join("\n\n")));
        }
        if let Some(expression) = named(flow, "conditionExpression").next() {
            self.add_expression(flow, expression, &mut outcome, is_split);
        }
        let source = plain(flow, "sourceRef");
        let source = source.and_then(|id| self.nodes.get(self.target(id)));
        let usual = source.and_then(|source| plain(*source, "default"));
        if usual.is_some_and(|id| plain(flow, "id") == Some(self.target(id))) {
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
        let language = plain(expression, "language").unwrap_or(self.language);
        let given = text_of(expression);
        if given.trim().is_empty() {
            return;
        }
        let test = feel::test(&given).filter(|_| language.ends_with("/FEEL/"));
        if let Some(test) = test {
            outcome.insert("test".to_owned(), test);
            return;
        }
        if outcome.contains_key("condition") {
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
            // Only a split can say which flow is the usual one
            let is_default = name == "default" && self.draft(node).is_some_and(Draft::has_default);
            let is_usual = USUAL.contains(&(name, one.value())) || is_default || is_read(of, name);
            if space == Some(MIF) || space == Some(XSI) || (space.is_none() && is_usual) {
                continue;
            }
            self.leave(&format!("The attribute `{name}` of a {of}"), node);
        }
    }
}
