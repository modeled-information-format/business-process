//! Holds the records of one process, as one source states it, against its other sources.

mod against;
mod error;
mod known;
mod left;
mod record;
mod runs;
mod sides;
mod suggest;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

pub use error::CompareError;
use known::Known;
use left::{Fields, Left};
use sides::{Matches, Side};
pub(crate) use sides::{definition, names_nobody};
use suggest::Suggestion;

use crate::Records;
use crate::log::record::uuid;
use crate::records::Record;

/// What to compare, and what a person says about it.
#[derive(Debug, Default)]
pub struct Comparing {
    /// The `entity_id` of the definition that the others are held against. It can be left out where
    /// the records hold one definition.
    pub process: Option<String>,
    /// Other definitions. If there are none, these are the ones with the same `process_key`.
    pub with: Vec<String>,
    /// Pairs of records that are the same, although their names differ.
    pub same: Vec<(String, String)>,
    /// Whether what is left over on both sides is not the same under other names.
    pub rest_differs: bool,
}

/// The kinds of disagreement that a comparison can find.
const MISSING: &str = "missing-element";
const EXTRA: &str = "extra-element";
const ORDER: &str = "order";
const PERFORMER: &str = "performer";
const CONDITION: &str = "condition";

/// What a source says, and the record that shows it.
#[derive(Clone, Debug)]
struct Claim<'a> {
    text: String,
    evidence: &'a Record,
}

/// What one side has to say about a difference.
#[derive(Clone, Debug, Default)]
struct Said<'a> {
    claims: Vec<Claim<'a>>,
    /// All evidence behind it, also what no claim names.
    evidence: Vec<&'a Record>,
}

/// One sure difference between the first definition and the other sources.
#[derive(Debug)]
struct Difference<'a> {
    kind: &'static str,
    /// What sets it apart from another difference of this kind about the same elements.
    topic: String,
    /// The question that a person has to settle.
    name: String,
    /// The elements of the first definition, and those of the others.
    ours: Vec<&'a Record>,
    theirs: Vec<&'a Record>,
    we_say: Said<'a>,
    /// The other sources, each with what it says.
    they_say: Vec<(&'a Record, Said<'a>)>,
}

impl<'a> Difference<'a> {
    /// All elements that it is about, each once, by their names.
    fn elements(&self) -> Vec<&'a Record> {
        by_name(self.ours.iter().chain(&self.theirs).copied())
    }

    /// Whether it is about what an automation did.
    fn of_automation(&self) -> bool {
        let mut runs = self.they_say.iter().map(|(source, _)| *source);
        runs.all(|run| !run.entity()["automation_id"].is_null())
    }

    /// What decides whether two differences are the same one.
    fn key(&self) -> (&'static str, String, Vec<&'a str>) {
        let ours = self.ours.iter().map(|one| one.path.as_str()).collect();
        (self.kind, self.topic.clone(), ours)
    }

    fn claims(&self) -> impl Iterator<Item = &Claim<'a>> {
        let theirs = self.they_say.iter().flat_map(|(_, said)| &said.claims);
        self.we_say.claims.iter().chain(theirs)
    }

    /// All evidence, that of the claims first, each once.
    fn evidence(&self) -> Vec<&'a Record> {
        let more = (self.we_say.evidence.iter())
            .chain(self.they_say.iter().flat_map(|(_, said)| &said.evidence));
        let mut seen = BTreeSet::new();
        let mut all: Vec<&Record> = self.claims().map(|claim| claim.evidence).collect();
        all.extend(more);
        all.retain(|one| seen.insert(one.path.as_str()));
        all
    }

    /// Adds what more sources say about the same difference.
    fn join(&mut self, other: Self) {
        let has = |claims: &[Claim<'_>], one: &Claim<'_>| {
            let mut claims = claims.iter();
            claims.any(|c| c.text == one.text && c.evidence.path == one.evidence.path)
        };
        for claim in other.we_say.claims {
            if !has(&self.we_say.claims, &claim) {
                self.we_say.claims.push(claim);
            }
        }
        // The question about a run asks for what happens, which includes what is written
        if other.they_say.iter().any(|(source, _)| is_run(source)) {
            self.name = other.name;
        }
        self.we_say.evidence.extend(other.we_say.evidence);
        self.theirs.extend(other.theirs);
        for (source, said) in other.they_say {
            let mut own = self.they_say.iter_mut();
            if let Some((_, own)) = own.find(|(own, _)| own.path == source.path) {
                own.claims.extend(said.claims);
                own.evidence.extend(said.evidence);
            } else {
                self.they_say.push((source, said));
            }
        }
    }
}

/// Something that may be a difference.
#[derive(Debug, Default)]
struct Open<'a> {
    elements: Vec<&'a Record>,
    why: String,
    /// Names that only lack a match, each list with what it is of.
    lists: Vec<(String, Vec<String>)>,
    suggestions: Vec<Suggestion<'a>>,
}

impl Open<'_> {
    /// What a person has to decide comes before what only lacks a match.
    fn place(&self) -> (bool, Vec<&str>, &str) {
        let ids = self.elements.iter().map(|one| one.name()).collect();
        (!self.lists.is_empty(), ids, &self.why)
    }

    fn to_json(&self) -> Value {
        let ids = |of: &[&Record]| of.iter().map(|one| one.name()).collect::<Value>();
        let mut entry = json!({"elements": ids(&self.elements), "why": self.why});
        if !self.lists.is_empty() {
            let lists = self.lists.iter();
            let lists = lists.map(|(of, names)| json!({"of": of, "names": names}));
            entry["lists"] = lists.collect();
        }
        if !self.suggestions.is_empty() {
            let pairs = self.suggestions.iter();
            let pairs = pairs.map(|one| json!({"same": ids(&one.same), "why": one.why}));
            entry["suggestions"] = pairs.collect();
        }
        entry
    }
}

/// What the comparison of one source gives.
#[derive(Debug, Default)]
struct Found<'a> {
    sure: Vec<Difference<'a>>,
    open: Vec<Open<'a>>,
    left: Left<'a>,
}

impl<'a> Found<'a> {
    /// Adds a difference, or says which side lacks evidence for it.
    fn add(&mut self, difference: Difference<'a>, sides: [String; 2]) {
        let [ours, theirs] = sides;
        let lacks = if difference.we_say.claims.is_empty() {
            ours
        } else if difference.they_say.iter().any(|(_, s)| s.claims.is_empty()) {
            theirs
        } else {
            self.sure.push(difference);
            return;
        };
        self.open.push(Open {
            elements: difference.elements(),
            why: format!(
                "{} {lacks} has no evidence for its side, so no record is written",
                difference.name
            ),
            ..Open::default()
        });
    }

    fn unsure(&mut self, elements: impl IntoIterator<Item = &'a Record>, why: String) {
        let elements = by_name(elements.into_iter());
        self.open.push(Open {
            elements,
            why,
            ..Open::default()
        });
    }
}

/// Where the sources of a process differ.
#[derive(Debug)]
pub struct Comparison<'a> {
    first: &'a Record,
    new: Vec<Difference<'a>>,
    /// Why the sources of each new one may differ.
    causes: Vec<&'static str>,
    open: Vec<Open<'a>>,
    known: Vec<Known<'a>>,
    left: Left<'a>,
}

impl<'a> Comparison<'a> {
    /// Compares one definition of a process with its other definitions and with its runs.
    ///
    /// # Errors
    ///
    /// Fails if a definition or a pair is named that the records do not have, or not in this way.
    pub fn of(records: &'a Records, asked: &Comparing) -> Result<Self, CompareError> {
        let first = sides::first(records, asked.process.as_deref())?;
        let others = sides::others(records, first, &asked.with)?;
        let ours = Side::new(records, first);
        let theirs: Vec<Side<'a>> = (others.into_iter())
            .map(|other| Side::new(records, other))
            .collect();
        sides::check_pairs(records, &asked.same, &ours, &theirs)?;
        let mut found = Found::default();
        for other in &theirs {
            let matches = Matches::new(&ours, other, asked).with_aliases(records, &asked.same);
            against::compare(records, [&ours, other], &matches, &mut found);
            let fields = Fields {
                records,
                definitions: [first, other.definition],
                matches: &matches,
            };
            fields.add(&mut found.left);
            found.left.of_side(other);
        }
        found.left.of_side(&ours);
        found.left.beside(records, first, &theirs);
        runs::compare(records, &ours, &mut found);
        let (mut new, mut known) = (Vec::new(), Vec::new());
        for one in joined(found.sure) {
            let address = format!("urn:mif:{}", uuid(&record::digest_of(first, &one)));
            match known::find(records, &one, &address) {
                Some(record) => known.push(record),
                None => new.push(one),
            }
        }
        let mut open = found.open;
        open.extend(known::unclear(&known));
        open.sort_by(|one, other| one.place().cmp(&other.place()));
        let causes = new.iter().map(|one| record::cause(records, first, one));
        Ok(Self {
            first,
            causes: causes.collect(),
            new,
            open,
            known,
            left: found.left,
        })
    }

    /// Whether there is nothing to look at. A difference that a record holds is nothing new, unless
    /// it was settled and is there again.
    pub fn is_quiet(&self) -> bool {
        self.new.is_empty() && self.open.is_empty() && self.known.iter().all(Known::is_quiet)
    }

    /// The result in one line for a person. It always says how much was not compared.
    pub fn summary(&self) -> String {
        format!(
            "{} new disagreements, {} not sure, {} already recorded, {} not compared. `not_compared` in the result says what and why",
            self.new.len(),
            self.open.len(),
            self.known.len(),
            self.left.count()
        )
    }

    /// The result as JSON.
    pub fn to_json(&self) -> Value {
        let ids = |of: &[&Record]| of.iter().map(|one| one.name()).collect::<Value>();
        let claim =
            |one: &Claim<'_>| json!({"claim": one.text, "evidence_id": one.evidence.name()});
        let new = self.new.iter().zip(&self.causes).map(|(one, cause)| {
            json!({
                "kind": one.kind,
                "name": one.name,
                "elements": ids(&one.elements()),
                "suspected_cause": cause,
                "claims": one.claims().map(claim).collect::<Value>(),
            })
        });
        json!({
            "disagreements": new.collect::<Value>(),
            "not_sure": self.open.iter().map(Open::to_json).collect::<Value>(),
            "already_recorded": self.known.iter().map(Known::to_json).collect::<Value>(),
            "not_compared": self.left.to_json(),
        })
    }
}

/// The differences, with those that several sources show as one, in a fixed order.
fn joined(all: Vec<Difference<'_>>) -> Vec<Difference<'_>> {
    let mut found: BTreeMap<_, Difference<'_>> = BTreeMap::new();
    for one in all {
        let key = one.key();
        if let Some(same) = found.get_mut(&key) {
            same.join(one);
        } else {
            found.insert(key, one);
        }
    }
    let mut found: Vec<Difference<'_>> = found.into_values().collect();
    for one in &mut found {
        one.they_say.sort_by_key(|(source, _)| source.name());
    }
    found.sort_by_key(|one| {
        let elements = one.elements().into_iter();
        let ids: Vec<&str> = elements.map(Record::name).collect();
        (ids, one.kind, one.name.clone())
    });
    found
}

fn is_run(record: &Record) -> bool {
    record.kind() == "process-run"
}

/// The records, each once, in the order of their names.
fn by_name<'a>(records: impl Iterator<Item = &'a Record>) -> Vec<&'a Record> {
    let mut all: Vec<&Record> = records.collect();
    all.sort_by_key(|one| (one.name(), one.path.as_str()));
    all.dedup_by_key(|one| one.path.as_str());
    all
}

/// A name in quotes.
fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

/// The name of a record in quotes, or else its `entity_id` or address.
fn named(record: &Record) -> String {
    let name = record.text("name");
    quoted(if name.is_empty() { record.name() } else { name })
}

/// What a record is called, or else what it says.
fn said(record: &Record) -> String {
    let name = record.text("name");
    if !name.trim().is_empty() {
        return name.to_owned();
    }
    let said = record.list("statements").iter();
    said.filter_map(Value::as_str).collect::<Vec<_>>().join(" ")
}

/// The name of a record with its `entity_id`, for a list.
fn in_list(record: &Record) -> String {
    format!("{} ({})", said(record), record.name())
        .trim_start()
        .to_owned()
}

/// Names as a person lists them.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [all @ .., last] => format!("{} and {last}", all.join(", ")),
    }
}

/// A text in the form in which two are compared: without capitals, and with single blanks.
fn plain(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
