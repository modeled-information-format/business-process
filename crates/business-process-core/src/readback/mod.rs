//! Tells the records of a process in plain sentences, for the people who do the work to correct.

mod error;
mod questions;
mod steps;
mod told;
mod words;

use std::collections::BTreeSet;

pub use error::ReadBackError;
use steps::Steps;
use told::Told;
use words::{line, mark, name, row, sentence, shown, texts, title, value};

use crate::Records;
use crate::compare::definition;
use crate::records::Record;

const ASK: &str = "Please read it, and tell us what is wrong, what is missing, and what you do in another way. The letters and numbers in brackets say which record a line comes from.";

/// What the text is about.
struct ReadBack<'a> {
    records: &'a Records,
    definition: &'a Record,
    steps: Steps<'a>,
    /// Each exception of the process, with the files of what it is an exception of.
    exceptions: Vec<(&'a Record, Vec<&'a str>)>,
    rules: Vec<&'a Record>,
}

/// The records of a process in plain sentences. The records hold every word that is not fixed.
///
/// # Errors
///
/// Fails if the process is not named, and the records do not hold exactly one.
pub fn read_back(records: &Records, process: Option<&str>) -> Result<String, ReadBackError> {
    let definition =
        definition(records, process).map_err(|known| ReadBackError::Process { known })?;
    Ok(ReadBack::new(records, definition).text())
}

impl<'a> ReadBack<'a> {
    fn new(records: &'a Records, definition: &'a Record) -> Self {
        let mut read = Self {
            records,
            definition,
            steps: Steps::new(records, definition),
            exceptions: Vec::new(),
            rules: Vec::new(),
        };
        let named = records.targets(definition, "has-element");
        let of = |one: &'a Record| -> Vec<&'a str> {
            let of = records.targets(one, "exception-of").into_iter();
            of.filter(|of| read.has(of))
                .map(|of| of.path.as_str())
                .collect()
        };
        let exceptions = records.iter();
        let exceptions = exceptions.filter(|one| is_current(one, "process-exception"));
        let exceptions = exceptions.map(|one| (one, of(one)));
        let mut exceptions: Vec<_> = exceptions
            .filter(|(one, of)| !of.is_empty() || named.iter().any(|part| part.path == one.path))
            .collect();
        exceptions.sort_by_key(|(one, _)| one.name());
        read.exceptions = exceptions;
        let rules = records.iter().filter(|one| is_current(one, "process-rule"));
        let mut rules: Vec<&Record> = rules.filter(|one| !read.governed(one).is_empty()).collect();
        rules.sort_by_key(|one| one.name());
        read.rules = rules;
        read
    }

    /// The process, its steps, its ends, its exceptions and its rules, as far as they are known.
    fn all(&self) -> impl Iterator<Item = &'a Record> {
        let steps = self.steps.all.iter().chain(&self.steps.ends);
        let exceptions = self.exceptions.iter().map(|(one, _)| one);
        let all = steps.chain(exceptions).chain(&self.rules).copied();
        std::iter::once(self.definition).chain(all)
    }

    /// Whether the steps have one fixed order.
    fn is_ordered(&self) -> bool {
        matches!(self.definition.text("flow_style"), "" | "ordered")
    }

    fn has(&self, record: &Record) -> bool {
        self.all().any(|one| one.path == record.path)
    }

    /// What a rule is about, as far as it belongs to the process.
    fn governed(&self, rule: &Record) -> Vec<&'a Record> {
        let ids = rule.list("applies_to_ids").iter();
        let ids = ids.filter_map(|id| self.records.by_id(id.as_str()?));
        let mut all = self.records.targets(rule, "governs-work");
        all.extend(ids);
        let mut seen = BTreeSet::new();
        all.retain(|one| self.has(one) && seen.insert(one.path.as_str()));
        all
    }

    fn text(&self) -> String {
        let follow = match self.definition.text("model_state") {
            "as-described" => "They follow what people said. ",
            "as-documented" => "They follow what documents say. ",
            "as-observed" => "They follow what logs or observation show. ",
            "as-prescribed" => "They follow what was approved. ",
            "to-be" => "They say how the work is to be done later. ",
            _ => "",
        };
        let title = shown(&name(self.definition));
        let first =
            format!("# {title}\n\nThis is what our records say about this work. {follow}{ASK}\n");
        let told: String =
            self.steps
                .all
                .iter()
                .zip(1..)
                .fold(String::new(), |mut told, (step, number)| {
                    self.step(step).write(&format!("{number}. "), 0, &mut told);
                    told
                });
        let is_told = |of: &[&str]| {
            let mut steps = self.steps.all.iter();
            steps.any(|step| of.contains(&step.path.as_str()))
        };
        let more = self.exceptions.iter().filter(|(_, of)| !is_told(of));
        let more = more.map(|(one, _)| self.exception(one, "This can happen:", self.definition));
        let confirmed = match list(self.confirmed()) {
            nobody if nobody.is_empty() => "Nobody has said so yet.\n".to_owned(),
            confirmed => confirmed,
        };
        let sections = [
            ("", list(self.about())),
            ("## The steps\n\n", told),
            ("## What else can happen\n\n", list(more)),
            (
                "## The rules\n\n",
                list(self.rules.iter().map(|rule| self.rule(rule))),
            ),
            ("## What we need to know\n\n", list(self.questions())),
            ("## Who said that it is right\n\n", confirmed),
        ];
        let sections = sections.into_iter().filter(|(_, all)| !all.is_empty());
        let sections = sections.map(|(title, all)| format!("{title}{all}"));
        let all: Vec<String> = std::iter::once(first).chain(sections).collect();
        all.join("\n")
    }

    /// What the definition says about the whole process.
    fn about(&self) -> impl Iterator<Item = Told> {
        let field = |before: &str, field: &str| {
            let text = Some(self.definition.text(field)).filter(|text| !text.trim().is_empty());
            text.map(|text| Told::new(format!("{before} {}", sentence(text))))
        };
        let several = |before: &str, field: &str| {
            let texts = texts(self.definition.list(field));
            let more: Vec<Told> = texts.iter().map(|text| Told::new(sentence(text))).collect();
            (!more.is_empty()).then(|| Told {
                text: before.to_owned(),
                more,
            })
        };
        let ends = self.definition.list("end_states").iter();
        let ends: Vec<String> = ends.map(|end| value(&end["label"])).collect();
        let ends = (!ends.is_empty())
            .then(|| Told::new(format!("It can end in these ways: {}.", ends.join(", "))));
        let owners = self.names(self.definition, "process-owned-by");
        let owners = match owners.as_slice() {
            [] => None,
            [one] => Some(Told::new(format!("{one} answers for it."))),
            all => Some(Told::new(format!("{} answer for it.", row(all, "and")))),
        };
        let free =
            (!self.is_ordered()).then(|| Told::new("The steps do not have one fixed order."));
        let all = [
            field("This is what it is for:", "purpose"),
            several("This shows that it went well:", "outcomes"),
            several("This has to be true before:", "preconditions"),
            field("This starts it:", "trigger"),
            field("This comes out of it:", "result"),
            ends,
            owners,
            free,
        ];
        all.into_iter().flatten()
    }

    /// The records that somebody confirmed, each with the roles and the days.
    fn confirmed(&self) -> impl Iterator<Item = Told> {
        let entry = |entry: &serde_json::Value| {
            let id = entry["role_id"].as_str().unwrap_or_default();
            let role = self.records.by_id_or_role(id);
            let role = role.map(name).filter(|name| !name.is_empty());
            let role = role.unwrap_or_else(|| line(id));
            format!("{role} on {}", value(&entry["confirmed_on"]))
        };
        self.all().filter_map(move |one| {
            let entries: Vec<String> = one.list("confirmations").iter().map(entry).collect();
            let title = sentence(&title(one));
            let text = format!("{title} {} {}.", mark(one), entries.join(", "));
            (!entries.is_empty()).then(|| Told::new(text))
        })
    }
}

/// Whether a record is of this kind and still holds.
fn is_current(record: &Record, kind: &str) -> bool {
    record.kind() == kind && !matches!(record.text("status"), "retired" | "superseded")
}

/// The lines of a part of the text.
fn list(all: impl IntoIterator<Item = Told>) -> String {
    let mut text = String::new();
    all.into_iter()
        .for_each(|one| one.write("- ", 0, &mut text));
    text
}
