//! Writes the decisions of a process as DMN 1.6, with a diagram of what each one needs.

use std::collections::BTreeMap;

use serde_json::Value;

use super::bpmn::{bounds, origin};
use super::feel;
use super::ids::Ids;
use super::layout::Area;
use super::lost::Notes;
use super::model::{note_stand_in, people};
use super::text::height;
use super::xml::Xml;
use crate::Records;
use crate::parts::{Parts, governed};
use crate::readback::steps::{Steps, after, leads_to};
use crate::records::Record;

const NAMESPACES: [(&str, &str); 5] = [
    ("xmlns", "https://www.omg.org/spec/DMN/20240513/MODEL/"),
    (
        "xmlns:dmndi",
        "https://www.omg.org/spec/DMN/20230324/DMNDI/",
    ),
    ("xmlns:dc", "http://www.omg.org/spec/DMN/20180521/DC/"),
    ("xmlns:di", "http://www.omg.org/spec/DMN/20180521/DI/"),
    ("xmlns:mif", "urn:mif:business-process"),
];

/// Something that tests compare, such as the output of a step.
struct Input<'a> {
    label: &'a str,
    /// Its name in FEEL.
    name: String,
    id: String,
    kind: Option<&'static str>,
    allowed: Vec<&'a Value>,
}

struct Decision<'a> {
    record: &'a Record,
    id: String,
    /// The outcomes that are rows of the table: the outcome, its input, and the cell.
    rows: Vec<(&'a Value, usize, String)>,
    default: Option<&'a Value>,
    /// Its rules and people, by their places.
    rules: Vec<usize>,
    people: Vec<usize>,
}

impl Decision<'_> {
    /// Which inputs it needs, each once, in the order of the rows.
    fn inputs(&self) -> Vec<usize> {
        let mut all: Vec<usize> = Vec::new();
        for (_, input, _) in &self.rows {
            if !all.contains(input) {
                all.push(*input);
            }
        }
        all
    }
}

pub(super) struct Decisions<'a> {
    pub(super) definition: &'a Record,
    pub(super) notes: Notes<'a>,
    id: String,
    all: Vec<Decision<'a>>,
    inputs: Vec<Input<'a>>,
    rules: Vec<(String, &'a Record)>,
    people: Vec<(String, &'a Record)>,
    ids: Ids,
}

/// The place of a record in a list that has it once.
fn place<'a>(all: &mut Vec<(String, &'a Record)>, ids: &mut Ids, record: &'a Record) -> usize {
    let known = all.iter().position(|(_, one)| one.path == record.path);
    known.unwrap_or_else(|| {
        all.push((ids.of(record.name()), record));
        all.len() - 1
    })
}

impl<'a> Decisions<'a> {
    pub(super) fn new(records: &'a Records, definition: &'a Record) -> Self {
        let mut ids = Ids::default();
        let id = ids.of(&format!("{}_decisions", definition.name()));
        let mut found = Self {
            definition,
            notes: Notes::default(),
            id,
            all: Vec::new(),
            inputs: Vec::new(),
            rules: Vec::new(),
            people: Vec::new(),
            ids,
        };
        let steps = Steps::new(records, definition);
        let rules = Parts::new(records, definition).rules;
        for step in steps.all.iter().copied() {
            if step.kind() == "decision-point" {
                found.add(records, &steps, step, &rules);
            }
        }
        found
    }

    fn add(
        &mut self,
        records: &'a Records,
        steps: &Steps<'a>,
        step: &'a Record,
        rules: &[&'a Record],
    ) {
        let is_chosen = matches!(step.text("gateway_kind"), "exclusive" | "inclusive");
        if !is_chosen || step.text("direction") == "join" {
            let what = "Nobody chooses here: all ways are taken, the first event decides, or ways only meet. DMN has no decision for that";
            self.notes.lost(what, step);
            return;
        }
        if !step.is_current() {
            let what = "The record of this decision is retired. It is there like any other, and its description says so";
            self.notes.shown(what, step);
        }
        let id = self.ids.of(step.name());
        let outcomes = step.list("outcomes");
        let default = outcomes.iter().find(|one| one["is_default"] == true);
        let mut rows = Vec::new();
        for outcome in outcomes {
            let is_default = default.is_some_and(|default| std::ptr::eq(default, outcome));
            let test = &outcome["test"];
            let cell = feel::cell(test).filter(|_| !is_default);
            if let Some(cell) = cell {
                rows.push((outcome, self.input(steps, step, test), cell));
            } else if !test.is_null() {
                let what = "The `test` of an outcome that is the default, or that FEEL has no way to write";
                self.notes.lost(what, step);
            }
        }
        if outcomes
            .iter()
            .filter(|one| one["is_default"] == true)
            .count()
            > 1
        {
            let what = "`is_default` of every outcome but the first that has it";
            self.notes.lost(what, step);
        }
        let without = outcomes
            .iter()
            .filter(|one| one["test"].is_null() && one["is_default"] != true);
        if rows.is_empty() {
            let what = "No outcome has a `test` that a table could hold, so there is no table. The outcomes stand in the description";
            self.notes.shown(what, step);
        } else if without.count() > 0 {
            let what = "An outcome without a `test` has no row in the table. It stands in the description, so the table alone does not decide";
            self.notes.shown(what, step);
        }
        let about = rules.iter().copied().filter(|rule| {
            governed(records, rule)
                .iter()
                .any(|one| one.path == step.path)
        });
        let rules = about
            .map(|rule| place(&mut self.rules, &mut self.ids, rule))
            .collect();
        note_stand_in(&mut self.notes, records, step);
        let people = people(records, step).into_iter();
        let people = people
            .map(|one| place(&mut self.people, &mut self.ids, one))
            .collect();
        self.all.push(Decision {
            record: step,
            id,
            rows,
            default,
            rules,
            people,
        });
    }

    /// The place of what a test compares.
    fn input(&mut self, steps: &Steps<'a>, step: &'a Record, test: &'a Value) -> usize {
        let label = test["input"].as_str().unwrap_or_default();
        if feel::name(label) != label {
            let what = "The name of an input has signs that FEEL could read in another way, so it is written with `_`";
            self.notes.shown(what, step);
        }
        let kind = feel::kind(&test["value"]);
        if let Some(place) = self.inputs.iter().position(|input| input.label == label) {
            if let Some(input) = self
                .inputs
                .get_mut(place)
                .filter(|input| input.kind != kind)
            {
                input.kind = None;
            }
            return place;
        }
        let mut name = feel::name(label);
        while self.inputs.iter().any(|input| input.name == name) {
            name.push('_');
        }
        let outputs = steps.all.iter().flat_map(|step| step.list("work_outputs"));
        let outputs = outputs.filter(|output| output["label"] == label);
        let lists: Option<Vec<&Vec<Value>>> = outputs
            .map(|output| output["allowed_values"].as_array())
            .collect();
        let mut allowed: Vec<&Value> = Vec::new();
        for value in lists.unwrap_or_default().into_iter().flatten() {
            if !allowed.contains(&value) {
                allowed.push(value);
            }
        }
        let number = self.inputs.len() + 1;
        let id = self
            .ids
            .of(&format!("{}_input_{number}", self.definition.name()));
        self.inputs.push(Input {
            label,
            name,
            id,
            kind,
            allowed,
        });
        self.inputs.len() - 1
    }

    /// The records that the file shows.
    pub(super) fn drawn(&self) -> Vec<&'a Record> {
        let decisions = self.all.iter().map(|decision| decision.record);
        let others = self
            .rules
            .iter()
            .chain(&self.people)
            .map(|(_, record)| *record);
        std::iter::once(self.definition)
            .chain(decisions)
            .chain(others)
            .collect()
    }

    pub(super) fn count(&self) -> Value {
        serde_json::json!({
            "decisions": self.all.len(),
            "tables": self.all.iter().filter(|one| !one.rows.is_empty()).count(),
            "rows": self.all.iter().map(|one| one.rows.len()).sum::<usize>(),
            "inputs": self.inputs.len(),
            "rules": self.rules.len(),
            "roles": self.people.len(),
        })
    }

    /// The whole file.
    pub(super) fn write(&mut self, records: &Records) -> String {
        let mut xml = Xml::new();
        let mut attributes = NAMESPACES.to_vec();
        let name = self.definition.text("name");
        attributes.extend([
            ("id", self.id.as_str()),
            ("name", name),
            ("namespace", "urn:mif:business-process"),
            ("exporter", "business-process"),
            ("exporterVersion", env!("CARGO_PKG_VERSION")),
            ("mif:record", self.definition.urn.as_str()),
        ]);
        xml.open("definitions", &attributes);
        for input in &self.inputs {
            let id = self.ids.of(&format!("{}_variable", input.id));
            xml.open("inputData", &[("id", &input.id), ("name", &input.name)]);
            if input.name != input.label {
                xml.text("description", &[], input.label);
            }
            let mut variable = vec![("id", id.as_str()), ("name", input.name.as_str())];
            variable.extend(input.kind.map(|kind| ("typeRef", kind)));
            xml.empty("variable", &variable);
            xml.close();
        }
        let mut needs = Vec::new();
        for place in 0..self.all.len() {
            self.decision(&mut xml, records, place, &mut needs);
        }
        for (id, rule) in &self.rules {
            let mut attributes = vec![("id", id.as_str()), ("name", rule.text("name"))];
            attributes.extend(origin(rule, id));
            xml.open("knowledgeSource", &attributes);
            let statements = rule.list("statements").iter().filter_map(Value::as_str);
            let statements: Vec<&str> = statements.collect();
            tell(&mut xml, "description", &statements.join("\n"));
            tell(&mut xml, "type", rule.text("constraint_type"));
            xml.close();
        }
        for (place, (id, role)) in self.people.iter().enumerate() {
            let mut attributes = vec![("id", id.as_str()), ("name", role.text("name"))];
            attributes.extend(origin(role, id));
            xml.open("organizationUnit", &attributes);
            for decision in self.all.iter().filter(|one| one.people.contains(&place)) {
                xml.empty("decisionMade", &[("href", &format!("#{}", decision.id))]);
            }
            xml.close();
        }
        self.drawing(&mut xml, &needs);
        xml.finish()
    }

    fn decision(&mut self, xml: &mut Xml, records: &Records, place: usize, needs: &mut Vec<Need>) {
        let Some(decision) = self.all.get(place) else {
            return;
        };
        let (id, record) = (decision.id.as_str(), decision.record);
        let mut attributes = vec![("id", id), ("name", record.text("name"))];
        attributes.extend(origin(record, id));
        xml.open("decision", &attributes);
        tell(xml, "description", &decision.description());
        tell(xml, "question", record.text("question"));
        let labels = record.list("outcomes").iter();
        let labels: Vec<&str> = labels.filter_map(|one| one["label"].as_str()).collect();
        tell(xml, "allowedAnswers", &labels.join(", "));
        let variable = self.ids.of(&format!("{id}_variable"));
        let mut attributes = vec![("id", variable.as_str()), ("name", record.text("name"))];
        // An inclusive decision can have several answers, which is a list
        let is_one = record.text("gateway_kind") == "exclusive";
        attributes.extend(is_one.then_some(("typeRef", "string")));
        xml.empty("variable", &attributes);
        let inputs = decision.inputs();
        let inputs = inputs.iter().filter_map(|input| self.inputs.get(*input));
        let inputs = inputs.map(|input| ("informationRequirement", "requiredInput", &input.id));
        let rules = decision
            .rules
            .iter()
            .filter_map(|rule| self.rules.get(*rule));
        let rules = rules.map(|(rule, _)| ("authorityRequirement", "requiredAuthority", rule));
        for (name, required, from) in inputs.chain(rules) {
            let need = self.ids.of(&format!("{id}_needs_{from}"));
            xml.open(name, &[("id", &need)]);
            xml.empty(required, &[("href", &format!("#{from}"))]);
            xml.close();
            needs.push(Need {
                id: need,
                from: from.clone(),
                to: id.to_owned(),
            });
        }
        for (role, _) in decision
            .people
            .iter()
            .filter_map(|place| self.people.get(*place))
        {
            xml.empty("decisionMaker", &[("href", &format!("#{role}"))]);
        }
        if !decision.rows.is_empty() {
            table(xml, &mut self.ids, records, decision, &self.inputs);
        }
        xml.close();
    }

    /// Rules above, decisions in the middle, and what they need below.
    fn drawing(&mut self, xml: &mut Xml, needs: &[Need]) {
        let rules = self
            .rules
            .iter()
            .map(|(id, rule)| (id.clone(), rule.text("name")));
        let decisions = self
            .all
            .iter()
            .map(|one| (one.id.clone(), one.record.text("name")));
        let inputs = self
            .inputs
            .iter()
            .map(|one| (one.id.clone(), one.name.as_str()));
        let rows: [Boxes<'_>; 3] = [
            (124, 63, rules.collect()),
            (180, 80, decisions.collect()),
            (124, 45, inputs.collect()),
        ];
        let mut areas: BTreeMap<String, Area> = BTreeMap::new();
        let mut order = Vec::new();
        let mut y = 80;
        for (width, least, row) in rows {
            let high = row.iter().map(|(_, name)| height(name, width - 24) + 24);
            let height = high.max().unwrap_or_default().max(least);
            for (place, (id, _)) in row.iter().enumerate() {
                let x = 160 + place * 220 + (180 - width) / 2;
                areas.insert(
                    id.clone(),
                    Area {
                        x,
                        y,
                        width,
                        height,
                    },
                );
                order.push(id.clone());
            }
            if !row.is_empty() {
                y += height + 80;
            }
        }
        let id = self.ids.of(&format!("{}_diagram", self.definition.name()));
        xml.open("dmndi:DMNDI", &[]);
        let name = self.definition.text("name");
        xml.open("dmndi:DMNDiagram", &[("id", &id), ("name", name)]);
        for of in order {
            let id = self.ids.of(&format!("{of}_shape"));
            xml.open("dmndi:DMNShape", &[("id", &id), ("dmnElementRef", &of)]);
            bounds(xml, areas.get(&of).copied().unwrap_or_default());
            xml.close();
        }
        for need in needs {
            let id = self.ids.of(&format!("{}_edge", need.id));
            xml.open("dmndi:DMNEdge", &[("id", &id), ("dmnElementRef", &need.id)]);
            let ends =
                [&need.from, &need.to].map(|end| areas.get(end).copied().unwrap_or_default());
            let [from, to] = ends;
            let is_below = from.y > to.y;
            let points = if is_below {
                [(from, from.y), (to, to.y + to.height)]
            } else {
                [(from, from.y + from.height), (to, to.y)]
            };
            for (area, y) in points {
                let x = (area.x + area.width / 2).to_string();
                xml.empty("di:waypoint", &[("x", &x), ("y", &y.to_string())]);
            }
            xml.close();
        }
        xml.close();
        xml.close();
    }
}

/// A row of the diagram: how wide its boxes are, how high at least, and the element and name of each.
type Boxes<'a> = (usize, usize, Vec<(String, &'a str)>);

/// A line of the diagram: what a decision needs.
struct Need {
    id: String,
    from: String,
    to: String,
}

impl Decision<'_> {
    /// What the table does not hold: the default, and outcomes without a row.
    fn description(&self) -> String {
        let mut lines = Vec::new();
        if !self.record.is_current() {
            lines.push("The record of this decision is retired.".to_owned());
        }
        for outcome in self.record.list("outcomes") {
            if self
                .rows
                .iter()
                .any(|(row, _, _)| std::ptr::eq(*row, outcome))
            {
                continue;
            }
            let label = outcome["label"].as_str().unwrap_or_default();
            let condition = outcome["condition"].as_str().unwrap_or_default().trim();
            let is_default = self.default.is_some_and(|one| std::ptr::eq(one, outcome));
            let when = if is_default {
                "if no other outcome applies"
            } else {
                ""
            };
            let parts: Vec<&str> = [when, condition]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect();
            if !parts.is_empty() {
                lines.push(format!("{label}: {}", parts.join(". ")));
            }
        }
        lines.join("\n")
    }
}

fn table(
    xml: &mut Xml,
    ids: &mut Ids,
    records: &Records,
    decision: &Decision<'_>,
    all: &[Input<'_>],
) {
    let (of, record) = (decision.id.as_str(), decision.record);
    let policy = if record.text("gateway_kind") == "exclusive" {
        "UNIQUE"
    } else {
        "COLLECT"
    };
    let id = ids.of(&format!("{of}_table"));
    xml.open("decisionTable", &[("id", &id), ("hitPolicy", policy)]);
    let inputs = decision.inputs();
    for input in inputs.iter().filter_map(|place| all.get(*place)) {
        let id = ids.of(&format!("{of}_tests_{}", input.id));
        xml.open("input", &[("id", &id), ("label", input.label)]);
        let kind = input.kind.map(|kind| ("typeRef", kind));
        xml.open("inputExpression", kind.as_slice());
        xml.text("text", &[], &input.name);
        xml.close();
        values(xml, "inputValues", &input.allowed);
        xml.close();
    }
    let id = ids.of(&format!("{of}_answer"));
    xml.open("output", &[("id", &id), ("typeRef", "string")]);
    let labels: Vec<&Value> = record
        .list("outcomes")
        .iter()
        .map(|one| &one["label"])
        .collect();
    values(xml, "outputValues", &labels);
    if let Some(default) = decision.default {
        entry(
            xml,
            "defaultOutputEntry",
            &feel::text(default["label"].as_str().unwrap_or_default()),
        );
    }
    xml.close();
    xml.empty("annotation", &[("name", "Next step")]);
    for (number, (outcome, input, cell)) in (1..).zip(&decision.rows) {
        let id = ids.of(&format!("{of}_answer_{number}"));
        xml.open("rule", &[("id", &id)]);
        tell(
            xml,
            "description",
            outcome["condition"].as_str().unwrap_or_default(),
        );
        for column in &inputs {
            entry(xml, "inputEntry", if column == input { cell } else { "-" });
        }
        entry(
            xml,
            "outputEntry",
            &feel::text(outcome["label"].as_str().unwrap_or_default()),
        );
        let next = after(records, record)
            .into_iter()
            .find(|to| leads_to(outcome, to));
        let next = next.map(|to| format!("{} ({})", to.text("name"), to.name()));
        entry(xml, "annotationEntry", &next.unwrap_or_default());
        xml.close();
    }
    xml.close();
}

fn entry(xml: &mut Xml, name: &'static str, text: &str) {
    xml.open(name, &[]);
    xml.text("text", &[], text);
    xml.close();
}

/// The values that something can have, if it is known.
fn values(xml: &mut Xml, name: &'static str, all: &[&Value]) {
    let all: Option<Vec<String>> = all.iter().map(|one| feel::value(one)).collect();
    if let Some(all) = all.filter(|all| !all.is_empty()) {
        entry(xml, name, &all.join(", "));
    }
}

fn tell(xml: &mut Xml, name: &'static str, text: &str) {
    if !text.trim().is_empty() {
        xml.text(name, &[], text);
    }
}
