//! Writes a process as BPMN 2.0.2, with its drawing.

use serde_json::Value;

use super::feel;
use super::ids::name as name_of;
use super::layout::{Area, layout};
use super::model::{Edge, Model, Shape};
use super::xml::Xml;
use crate::records::Record;

const NAMESPACES: [(&str, &str); 6] = [
    ("xmlns:bpmn", "http://www.omg.org/spec/BPMN/20100524/MODEL"),
    ("xmlns:bpmndi", "http://www.omg.org/spec/BPMN/20100524/DI"),
    ("xmlns:dc", "http://www.omg.org/spec/DD/20100524/DC"),
    ("xmlns:di", "http://www.omg.org/spec/DD/20100524/DI"),
    ("xmlns:mif", "urn:mif:business-process"),
    ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
];

/// The whole file.
pub(super) fn write(model: &mut Model<'_>) -> String {
    let mut xml = Xml::new();
    let id = model.ids.of(&format!("{}_definitions", model.id));
    let mut attributes = NAMESPACES.to_vec();
    attributes.extend([
        ("id", id.as_str()),
        ("targetNamespace", "urn:mif:business-process"),
        ("exporter", "business-process"),
        ("exporterVersion", env!("CARGO_PKG_VERSION")),
    ]);
    xml.open("bpmn:definitions", &attributes);
    let [collaboration, pool] =
        ["collaboration", "pool"].map(|part| model.ids.of(&format!("{}_{part}", model.id)));
    xml.open("bpmn:collaboration", &[("id", &collaboration)]);
    let name = model.definition.text("name");
    xml.empty(
        "bpmn:participant",
        &[("id", &pool), ("name", name), ("processRef", &model.id)],
    );
    xml.close();
    for one in &model.resources {
        let mut attributes = vec![("id", one.id.as_str()), ("name", one.record.text("name"))];
        attributes.extend(origin(one.record));
        attributes.push(("mif:type", one.record.kind()));
        xml.empty("bpmn:resource", &attributes);
    }
    process(&mut xml, model);
    drawing(&mut xml, model, [&collaboration, &pool]);
    xml.finish()
}

/// Which record an element comes from. Its `entity_id` is named too, if it has one.
pub(super) fn origin(record: &Record) -> Vec<(&'static str, &str)> {
    let entity = Some(("mif:entity", record.id())).filter(|(_, own)| !own.is_empty());
    std::iter::once(("mif:record", record.urn.as_str()))
        .chain(entity)
        .collect()
}

/// A text about an element. Its identifier says what it is.
fn tell(xml: &mut Xml, model: &mut Model<'_>, of: &str, what: &str, text: &str) {
    if !text.trim().is_empty() {
        let id = model.ids.of(&format!("{of}_{what}"));
        xml.text("bpmn:documentation", &[("id", &id)], text);
    }
}

fn tell_exceptions(xml: &mut Xml, model: &mut Model<'_>, of: &str, at: Option<usize>) {
    let told = model.told.iter().filter(|(_, place)| *place == at);
    let told: Vec<&Record> = told.map(|(exception, _)| *exception).collect();
    for exception in told {
        let parts = ["name", "detected_when", "handling"].map(|field| exception.text(field).trim());
        let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        let what = format!("exception_{}", exception.name());
        tell(xml, model, of, &what, &parts.join("\n"));
    }
}

fn process(xml: &mut Xml, model: &mut Model<'_>) {
    let (id, definition) = (model.id.clone(), model.definition);
    let mut attributes = vec![
        ("id", id.as_str()),
        ("name", definition.text("name")),
        ("isExecutable", "false"),
    ];
    attributes.extend(origin(definition));
    xml.open("bpmn:process", &attributes);
    tell(xml, model, &id, "purpose", definition.text("purpose"));
    tell_exceptions(xml, model, &id, None);
    lanes(xml, model);
    for place in 0..model.nodes.len() {
        node(xml, model, place);
    }
    for place in 0..model.edges.len() {
        flow(xml, model, place);
    }
    xml.close();
}

fn lanes(xml: &mut Xml, model: &mut Model<'_>) {
    if model.lanes.is_empty() {
        return;
    }
    let id = model.ids.of(&format!("{}_lanes", model.id));
    xml.open("bpmn:laneSet", &[("id", &id)]);
    for (place, lane) in model.lanes.iter().enumerate() {
        let mut attributes = vec![("id", lane.id.as_str()), ("name", lane.name.as_str())];
        let origin = lane.record.map(|record| origin(record));
        attributes.extend(origin.unwrap_or_default());
        attributes.push(("mif:type", lane.record.map_or("nobody", Record::kind)));
        xml.open("bpmn:lane", &attributes);
        let nodes = model.nodes.iter();
        for node in nodes.filter(|node| node.lane == place && node.is_in_lane) {
            xml.text("bpmn:flowNodeRef", &[], &node.id);
        }
        xml.close();
    }
    xml.close();
}

fn node(xml: &mut Xml, model: &mut Model<'_>, place: usize) {
    let Some(node) = model.nodes.get(place) else {
        return;
    };
    let (id, record, shape) = (node.id.clone(), node.record, node.shape);
    let (name, kind) = shape.event(record);
    let ends = |is_it: &dyn Fn(&Edge<'_>) -> bool| -> Vec<String> {
        let edges = model.edges.iter().filter(|edge| is_it(edge));
        edges.map(|edge| edge.id.clone()).collect()
    };
    let (into, out) = (
        ends(&|edge| edge.to == place),
        ends(&|edge| edge.from == place),
    );
    let host = match shape {
        Shape::Border(host) => model.nodes.get(host).map(|host| host.id.clone()),
        _ => None,
    };
    let called = model.called.get(&place).copied();
    let called = called.map(|called| (name_of(called.name()), called.urn.as_str()));
    let default = model.edges.iter().find(|edge| {
        edge.from == place
            && edge
                .outcome
                .is_some_and(|outcome| outcome["is_default"] == true)
    });
    let can_default = matches!(name, "bpmn:exclusiveGateway" | "bpmn:inclusiveGateway");
    let default = default.filter(|_| can_default).map(|edge| edge.id.clone());
    let marked = record.list("outcomes").iter();
    let marked = marked
        .filter(|outcome| outcome["is_default"] == true)
        .count();
    if marked > usize::from(default.is_some()) {
        let what = "`is_default` of an outcome. Only the first one counts, and only an exclusive or inclusive decision can have it";
        model.notes.lost(what, record);
    }
    let mut attributes = vec![("id", id.as_str()), ("name", record.text("name"))];
    if let Shape::Gateway(_) = shape {
        let is_join = record.text("direction") == "join";
        let wanted = if is_join { "Converging" } else { "Diverging" };
        let direction = match (into.len(), out.len()) {
            (2.., 2..) => "Mixed",
            (2.., _) => "Converging",
            (_, 2..) => "Diverging",
            _ => "Unspecified",
        };
        attributes.push(("gatewayDirection", direction));
        if direction != wanted {
            attributes.push(("mif:direction", record.text("direction")));
        }
    }
    attributes.extend(host.as_deref().map(|host| ("attachedToRef", host)));
    if let Some((name, urn)) = &called {
        attributes.extend([("calledElement", name.as_str()), ("mif:called", *urn)]);
    }
    attributes.extend(default.as_deref().map(|flow| ("default", flow)));
    attributes.extend(origin(record));
    xml.open(name, &attributes);
    if !record.is_current() {
        tell(
            xml,
            model,
            &id,
            "retired",
            "The record of this step is retired.",
        );
    }
    for (number, one) in (1..).zip(record.list("instructions")) {
        let what = format!("instruction_{number}");
        tell(xml, model, &id, &what, one.as_str().unwrap_or_default());
    }
    for field in ["question", "timing", "handling"] {
        tell(xml, model, &id, field, record.text(field));
    }
    tell_exceptions(xml, model, &id, Some(place));
    for (name, all) in [("bpmn:incoming", into), ("bpmn:outgoing", out)] {
        for flow in all {
            xml.text(name, &[], &flow);
        }
    }
    if let Shape::Task(_) = shape {
        results(xml, model, &id, record);
        performers(xml, model, &id, place);
    }
    if let Some(kind) = kind {
        event_kind(xml, model, &id, kind, record);
    }
    xml.close();
}

/// What an activity gives, as its data outputs. BPMN asks for the two sets.
fn results(xml: &mut Xml, model: &mut Model<'_>, of: &str, record: &Record) {
    let results = record.list("work_outputs");
    if results.is_empty() {
        return;
    }
    let [all, inputs, outputs] =
        ["results", "inputs", "outputs"].map(|part| model.ids.of(&format!("{of}_{part}")));
    xml.open("bpmn:ioSpecification", &[("id", &all)]);
    let mut ids = Vec::new();
    for (number, result) in (1..).zip(results) {
        let id = model.ids.of(&format!("{of}_result_{number}"));
        let texts = [("done_when".to_owned(), result["done_when"].as_str())];
        let values = result["allowed_values"].as_array().into_iter().flatten();
        let values = (1..)
            .zip(values)
            .map(|(number, value)| (format!("value_{number}"), value.as_str()));
        let texts = texts.into_iter().chain(values);
        let texts = texts.filter_map(|(what, text)| Some((what, text?)));
        let texts: Vec<(String, &str)> =
            texts.filter(|(_, text)| !text.trim().is_empty()).collect();
        let name = result["label"].as_str().unwrap_or_default();
        let attributes = [("id", id.as_str()), ("name", name)];
        if texts.is_empty() {
            xml.empty("bpmn:dataOutput", &attributes);
        } else {
            xml.open("bpmn:dataOutput", &attributes);
            for (what, text) in texts {
                tell(xml, model, &id, &what, text);
            }
            xml.close();
        }
        ids.push(id);
    }
    xml.empty("bpmn:inputSet", &[("id", &inputs)]);
    xml.open("bpmn:outputSet", &[("id", &outputs)]);
    for id in ids {
        xml.text("bpmn:dataOutputRefs", &[], &id);
    }
    xml.close();
    xml.close();
}

fn performers(xml: &mut Xml, model: &mut Model<'_>, of: &str, place: usize) {
    let all = model.performers.get(&place).into_iter().flatten();
    let all = all.filter_map(|one| Some(model.resources.get(*one)?.id.clone()));
    let all: Vec<String> = all.collect();
    for (number, resource) in (1..).zip(all) {
        let id = model.ids.of(&format!("{of}_performer_{number}"));
        xml.open("bpmn:performer", &[("id", &id)]);
        xml.text("bpmn:resourceRef", &[], &resource);
        xml.close();
    }
}

fn event_kind(xml: &mut Xml, model: &mut Model<'_>, of: &str, kind: &str, record: &Record) {
    let id = model.ids.of(&format!("{of}_{kind}"));
    let id = [("id", id.as_str())];
    let name = match kind {
        "message" => "bpmn:messageEventDefinition",
        "timer" => "bpmn:timerEventDefinition",
        "signal" => "bpmn:signalEventDefinition",
        "error" => "bpmn:errorEventDefinition",
        _ => {
            // BPMN asks for a condition. If the record says none, its name has to do
            let when = Some(record.text("detected_when")).filter(|when| !when.trim().is_empty());
            let name = record.text("name");
            let stands_for = when.is_none().then_some(("mif:stands-for", name));
            xml.open("bpmn:conditionalEventDefinition", &id);
            xml.text(
                "bpmn:condition",
                stands_for.as_slice(),
                when.unwrap_or(name),
            );
            xml.close();
            return;
        },
    };
    xml.empty(name, &id);
}

fn flow(xml: &mut Xml, model: &mut Model<'_>, place: usize) {
    let Some(edge) = model.edges.get(place) else {
        return;
    };
    let from = model.nodes.get(edge.from);
    let ends = [from, model.nodes.get(edge.to)];
    let [source, target] = ends.map(|node| node.map(|node| node.id.clone()).unwrap_or_default());
    let shape = from.map(|node| node.shape);
    let (id, outcome) = (edge.id.clone(), edge.outcome.unwrap_or(&Value::Null));
    let label = edge.label().to_owned();
    let record = from.map(|node| node.record);
    let condition = outcome["condition"].as_str().unwrap_or_default();
    let is_default = outcome["is_default"] == true;
    let can_test = matches!(
        shape,
        Some(Shape::Gateway(
            "bpmn:exclusiveGateway" | "bpmn:inclusiveGateway"
        ))
    );
    let test = feel::expression(&outcome["test"]).filter(|_| can_test && !is_default);
    if let Some(record) = record.filter(|_| test.is_none() && !outcome["test"].is_null()) {
        let what = "The `test` of an outcome. BPMN has no place for it there, or its input is no name in FEEL";
        model.notes.lost(what, record);
    }
    let name = Some(label.as_str()).filter(|label| !label.is_empty());
    let mut attributes = vec![("id", id.as_str())];
    attributes.extend(name.map(|name| ("name", name)));
    attributes.extend([
        ("sourceRef", source.as_str()),
        ("targetRef", target.as_str()),
    ]);
    if condition.trim().is_empty() && test.is_none() {
        xml.empty("bpmn:sequenceFlow", &attributes);
        return;
    }
    xml.open("bpmn:sequenceFlow", &attributes);
    tell(xml, model, &id, "condition", condition);
    if let Some(test) = test {
        let kind = [
            ("xsi:type", "bpmn:tFormalExpression"),
            ("language", feel::LANGUAGE),
        ];
        xml.text("bpmn:conditionExpression", &kind, &test);
    }
    xml.close();
}

pub(super) fn bounds(xml: &mut Xml, area: Area) {
    let [x, y, width, height] =
        [area.x, area.y, area.width, area.height].map(|number| number.to_string());
    let attributes = [
        ("x", &*x),
        ("y", &*y),
        ("width", &*width),
        ("height", &*height),
    ];
    xml.empty("dc:Bounds", &attributes);
}

fn label(xml: &mut Xml, area: Option<Area>) {
    if let Some(area) = area {
        xml.open("bpmndi:BPMNLabel", &[]);
        bounds(xml, area);
        xml.close();
    }
}

fn shape(
    xml: &mut Xml,
    model: &mut Model<'_>,
    of: &str,
    more: &[(&str, &str)],
    area: Area,
    name: Option<Area>,
) {
    let id = model.ids.of(&format!("{of}_shape"));
    let mut attributes = vec![("id", id.as_str()), ("bpmnElement", of)];
    attributes.extend(more);
    xml.open("bpmndi:BPMNShape", &attributes);
    bounds(xml, area);
    label(xml, name);
    xml.close();
}

fn drawing(xml: &mut Xml, model: &mut Model<'_>, [collaboration, pool]: [&str; 2]) {
    let places = layout(model);
    let [diagram, plane] =
        ["diagram", "plane"].map(|part| model.ids.of(&format!("{}_{part}", model.id)));
    xml.open("bpmndi:BPMNDiagram", &[("id", &diagram)]);
    xml.open(
        "bpmndi:BPMNPlane",
        &[("id", &plane), ("bpmnElement", collaboration)],
    );
    let flat = [("isHorizontal", "true")];
    shape(xml, model, pool, &flat, places.pool, None);
    let lanes: Vec<String> = model.lanes.iter().map(|lane| lane.id.clone()).collect();
    for (id, area) in lanes.iter().zip(&places.lanes) {
        shape(xml, model, id, &flat, *area, None);
    }
    let nodes = model.nodes.iter().map(|node| (node.id.clone(), node.shape));
    let nodes: Vec<(String, Shape)> = nodes.collect();
    for ((id, kind), (area, name)) in nodes.iter().zip(places.nodes.iter().zip(&places.names)) {
        let marked = [("isMarkerVisible", "true")];
        let is_marked = *kind == Shape::Gateway("bpmn:exclusiveGateway");
        let more = if is_marked { &marked[..] } else { &[] };
        shape(xml, model, id, more, *area, *name);
    }
    let edges: Vec<String> = model.edges.iter().map(|edge| edge.id.clone()).collect();
    for (id, (points, name)) in edges.iter().zip(&places.flows) {
        let edge = model.ids.of(&format!("{id}_edge"));
        xml.open("bpmndi:BPMNEdge", &[("id", &edge), ("bpmnElement", id)]);
        for (x, y) in points {
            xml.empty(
                "di:waypoint",
                &[("x", &x.to_string()), ("y", &y.to_string())],
            );
        }
        label(xml, *name);
        xml.close();
    }
    xml.close();
    xml.close();
}
