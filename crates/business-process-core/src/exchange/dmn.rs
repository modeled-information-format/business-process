//! Writes the decisions of a process as DMN 1.6, with a diagram of what each one needs.

use std::collections::{BTreeMap, BTreeSet};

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
    /// Its name in FEEL.
    name: String,
    /// The outcomes that are rows of the table: the outcome, its input, and the cell.
    rows: Vec<(&'a Value, usize, String)>,
    default: Option<&'a Value>,
    /// Whether the table gives the default if no row fits.
    gives_default: bool,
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
        found.name_decisions();
        found.note_rules(records);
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
        let gives_default = self.note_answers(step, default, &rows);
        self.note_next(records, step);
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
            name: String::new(),
            rows,
            default,
            gives_default,
            rules,
            people,
        });
    }

    /// Notes what the table does not answer. Returns whether it can give the default: only if that
    /// is right whenever no row fits.
    fn note_answers(
        &mut self,
        step: &'a Record,
        default: Option<&Value>,
        rows: &[(&Value, usize, String)],
    ) -> bool {
        let outcomes = step.list("outcomes");
        let defaults = outcomes.iter().filter(|one| one["is_default"] == true);
        if defaults.count() > 1 {
            let what = "`is_default` of every outcome but the first that has it";
            self.notes.lost(what, step);
        }
        let judged = &step.entity()["judgment_needed"];
        if *judged == true {
            let what = "A person has to judge this decision. The description says so, and the table does not give the default";
            self.notes.shown(what, step);
        } else if !judged.is_null() {
            let what = "`judgment_needed` of a decision-point, where it is false";
            self.notes.lost(what, step);
        }
        if rows.is_empty() {
            let what = "No outcome has a `test` that a table could hold, so there is no table. The outcomes stand in the description";
            self.notes.shown(what, step);
            return false;
        }
        let mut labels = BTreeSet::new();
        if !outcomes
            .iter()
            .all(|one| labels.insert(one["label"].as_str()))
        {
            let what = "Several outcomes have the same label, so the answer of the table does not say which one it is";
            self.notes.shown(what, step);
        }
        let has_row = |one: &Value| rows.iter().any(|(row, _, _)| std::ptr::eq(*row, one));
        let is_chosen = |one: &Value| default.is_some_and(|default| std::ptr::eq(default, one));
        let is_open = outcomes.iter().any(|one| !has_row(one) && !is_chosen(one));
        if is_open {
            let what = "An outcome without a `test` has no row in the table. It stands in the description, so the table alone does not decide";
            self.notes.shown(what, step);
        }
        if default.is_none() {
            return false;
        }
        let first = rows.first().map(|(_, input, _)| input);
        let has_several = rows.iter().any(|(_, input, _)| Some(input) != first);
        if is_open {
            let what = "An outcome without a row can apply where no row fits. So the table does not give the default, which stands in the description";
            self.notes.shown(what, step);
        } else if has_several && *judged != true {
            let what = "The table compares several inputs. If one is missing, no row may fit, so the table does not give the default, which stands in the description";
            self.notes.shown(what, step);
        }
        !is_open && !has_several && *judged != true
    }

    /// Notes what the file does not say about the steps after a decision.
    fn note_next(&mut self, records: &'a Records, step: &'a Record) {
        let outcomes = step.list("outcomes");
        let next = after(records, step);
        if outcomes
            .iter()
            .any(|one| !next.iter().any(|to| leads_to(one, to)))
        {
            let what = "An outcome that does not lead to a step in the folder";
            self.notes.lost(what, step);
        }
        if next
            .iter()
            .any(|to| !outcomes.iter().any(|one| leads_to(one, to)))
        {
            let what = "A link `followed-by` that no outcome leads along";
            self.notes.lost(what, step);
        }
    }

    /// Gives each decision a name that nothing else in the file has.
    fn name_decisions(&mut self) {
        let mut used: Vec<String> = self.inputs.iter().map(|input| input.name.clone()).collect();
        for decision in &mut self.all {
            let given = decision.record.text("name");
            let mut name = feel::title(given);
            if name != given {
                let what = "The name of the decision has signs that FEEL does not allow there. They are `_`, or left out at an end. Its `label` has the name";
                self.notes.shown(what, decision.record);
            }
            if used.contains(&name) {
                let what = "Another name in the file is the same, so that of the decision has a `_` more. Its `label` has the name";
                self.notes.shown(what, decision.record);
            }
            while used.contains(&name) {
                name.push('_');
            }
            used.push(name.clone());
            decision.name = name;
        }
    }

    /// Notes the rules that are about more than the decisions in the file.
    fn note_rules(&mut self, records: &'a Records) {
        let is_here = |path: &str| self.all.iter().any(|one| one.record.path == path);
        for (_, rule) in &self.rules {
            let ids = rule.list("applies_to_ids").iter().filter_map(Value::as_str);
            let mut unknown = ids.filter(|id| records.by_id(id).is_none());
            let mut others = governed(records, rule).into_iter();
            if others.any(|one| !is_here(&one.path)) || unknown.next().is_some() {
                let what = "What a rule governs beside the decisions in the file";
                self.notes.lost(what, rule);
            }
        }
    }

    /// The place of what a test compares.
    fn input(&mut self, steps: &Steps<'a>, step: &'a Record, test: &'a Value) -> usize {
        let label = test["input"].as_str().unwrap_or_default();
        if feel::name(label) != label {
            let what = "The name of an input has signs that FEEL could read in another way, so it is written with `_`";
            self.notes.shown(what, step);
        }
        let place = self.input_place(steps, label, feel::kind(&test["value"]));
        let given = self.inputs.get(place).map(|input| input.name.as_str());
        if given != Some(&feel::name(label)) {
            let what = "Two inputs would have one name in FEEL, so one has a `_` more";
            self.notes.shown(what, step);
        }
        place
    }

    fn input_place(
        &mut self,
        steps: &Steps<'a>,
        label: &'a str,
        kind: Option<&'static str>,
    ) -> usize {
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
        // A type that one of its own values does not have would be wrong
        let kind = kind.filter(|kind| allowed.iter().all(|one| feel::kind(one) == Some(kind)));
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
            "rows": self.all.iter().map(|one| one.rows.len() + usize::from(one.gives_default)).sum::<usize>(),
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
        ]);
        attributes.extend(origin(self.definition, &self.id));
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
        let mut attributes = vec![("id", id), ("name", decision.name.as_str())];
        let label = Some(record.text("name")).filter(|label| *label != decision.name);
        attributes.extend(label.map(|label| ("label", label)));
        attributes.extend(origin(record, id));
        xml.open("decision", &attributes);
        tell(xml, "description", &decision.description(records));
        tell(xml, "question", record.text("question"));
        let labels = record.list("outcomes").iter();
        let labels: Vec<&str> = labels.filter_map(|one| one["label"].as_str()).collect();
        tell(xml, "allowedAnswers", &labels.join(", "));
        let variable = self.ids.of(&format!("{id}_variable"));
        let mut attributes = vec![("id", variable.as_str()), ("name", decision.name.as_str())];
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
            .map(|one| (one.id.clone(), one.name.as_str()));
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
    fn description(&self, records: &Records) -> String {
        let mut lines = Vec::new();
        if !self.record.is_current() {
            lines.push("The record of this decision is retired.".to_owned());
        }
        if self.record.entity()["judgment_needed"] == true {
            let line = "A person has to judge this. The conditions alone do not settle it.";
            lines.push(line.to_owned());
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
            let when = match (is_default, condition) {
                (true, _) => "if no other outcome applies",
                (false, "") => "no condition is stated",
                _ => "",
            };
            let next = next_step(records, self.record, outcome);
            let next = next
                .map(|next| format!("Next step: {next}"))
                .unwrap_or_default();
            let parts = [when, condition.trim_end_matches('.'), &next].into_iter();
            let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
            lines.push(format!("{label}: {}", parts.join(". ")));
        }
        lines.join("\n")
    }
}

/// The step that an outcome leads to, for people.
fn next_step(records: &Records, decision: &Record, outcome: &Value) -> Option<String> {
    let mut next = after(records, decision).into_iter();
    let next = next.find(|to| leads_to(outcome, to))?;
    Some(format!("{} ({})", next.text("name"), next.name()))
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
    let labels = record.list("outcomes").iter();
    let labels = labels.filter_map(|one| one["label"].as_str());
    // A label is always a text, also if it looks like a date
    let labels: Vec<String> = labels.map(feel::text).collect();
    entry(xml, "outputValues", &labels.join(", "));
    if let Some(default) = decision.default.filter(|_| decision.gives_default) {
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
        let next = next_step(records, record, outcome);
        entry(xml, "annotationEntry", &next.unwrap_or_default());
        xml.close();
    }
    // Else the table would give the default for a value that nobody knows
    let missing = inputs.first().and_then(|place| all.get(*place));
    if let Some(input) = missing.filter(|_| decision.gives_default) {
        let id = ids.of(&format!("{of}_answer_missing"));
        xml.open("rule", &[("id", &id)]);
        let what = format!(
            "The value of {} is missing, so the table gives no answer",
            input.label
        );
        tell(xml, "description", &what);
        entry(xml, "inputEntry", "null");
        entry(xml, "outputEntry", "null");
        entry(xml, "annotationEntry", "");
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
