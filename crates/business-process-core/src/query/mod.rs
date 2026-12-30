//! Ready-made questions about the records of a process, with the evidence behind each answer.

mod affects;
mod error;
mod map;
mod paths;
mod people;
mod support;
mod told;
mod ways;

use std::collections::{BTreeMap, BTreeSet};

pub use error::QueryError;
use map::{Map, Place};
use people::Row;
use serde_json::{Value, json};
use ways::{Spot, Way, join, ways};

use crate::{Records, check_processes};

/// What is asked. Each name is an `entity_id`, an address, or the whole name of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Query {
    /// What comes next after a step, and under which condition.
    Next {
        /// The step.
        element: String,
        /// Only what follows if the decision has this outcome.
        outcome: Option<String>,
        /// How many steps to go on.
        steps: usize,
    },
    /// Every path from one step to another, with its conditions, the shortest first.
    Paths {
        /// The first step.
        from: String,
        /// The last step.
        to: String,
        /// How many paths to give.
        limit: usize,
    },
    /// The steps of a process and of all its subprocesses, with who does them.
    Steps {
        /// The process. Needed only if the records hold several that are no subprocess.
        process: Option<String>,
        /// Whose steps.
        who: Who,
    },
    /// The activities that a process of their own describes, at every level.
    Nested {
        /// The process, as in `Steps`.
        process: Option<String>,
    },
    /// What a change to a step, a rule, a role, a system or any other record affects.
    Affects {
        /// The record that changes.
        element: String,
    },
    /// Which evidence supports a record, and who disagrees.
    Evidence {
        /// The record.
        element: String,
    },
}

/// Whose steps are asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Who {
    /// Those of everybody, and those that nobody does, such as events.
    Everybody,
    /// Those that this role, unit or system does or decides.
    By(String),
    /// Those that others do or decide, and those whose performer the records leave open.
    NotBy(String),
}

/// The answer to a question.
#[derive(Debug)]
pub struct Found {
    /// What was asked: the kind of question, and the records it is about.
    asked: Value,
    answer: Vec<Value>,
    elements: BTreeMap<String, Value>,
    evidence: BTreeMap<String, Value>,
    /// What the answer cannot say.
    notes: Vec<String>,
    /// What is wrong with the records.
    problems: Vec<String>,
}

impl Found {
    /// The answer as JSON. `answer` has the result, `elements` says more about each record that it names, `evidence` has
    /// the sources with their exact words, `notes` says what the records leave open, and `problems` what is wrong with them.
    pub fn to_json(&self) -> Value {
        json!({
            "asked": self.asked,
            "answer": self.answer,
            "elements": self.elements,
            "evidence": self.evidence,
            "notes": self.notes,
            "problems": self.problems,
        })
    }

    /// Whether there is an answer, and nothing that a reader has to know beside it.
    pub const fn is_whole(&self) -> bool {
        !self.answer.is_empty() && self.notes.is_empty() && self.problems.is_empty()
    }
}

/// Answers a question from the records alone.
///
/// # Errors
///
/// Fails if a record or a process that is asked for is not there or not clear.
pub fn ask(records: &Records, query: &Query) -> Result<Found, QueryError> {
    let map = Map::new(records);
    let mut asking = Asking {
        map: &map,
        named: BTreeSet::new(),
        notes: Vec::new(),
    };
    let (asked, answer, has_evidence) = match query {
        Query::Next {
            element,
            outcome,
            steps,
        } => asking.next(element, outcome.as_deref(), *steps)?,
        Query::Paths { from, to, limit } => asking.paths(from, to, *limit)?,
        Query::Steps { process, who } => asking.steps(process.as_deref(), who)?,
        Query::Nested { process } => asking.nested(process.as_deref())?,
        Query::Affects { element } => asking.affects(element)?,
        Query::Evidence { element } => asking.evidence(element)?,
    };
    let Asking { named, notes, .. } = asking;
    let sources = named.iter().flat_map(|place| {
        let mut all = map.to(*place, "evidenced-by");
        all.extend(map.disputes(*place));
        all
    });
    let sources: BTreeSet<Place> = sources.filter(|_| has_evidence).collect();
    // The answer names who does a step, so it also says what that name stands for
    let more = named.iter().flat_map(|place| {
        let mut all = map.performers(*place);
        all.extend(map.to(*place, "decomposed-as"));
        all.extend(map.from(*place, "has-element"));
        all
    });
    let more: BTreeSet<Place> = more.collect();
    let about = |place: &Place| (map.label(*place).to_owned(), map.about(*place));
    let item = |place: &Place| (map.label(*place).to_owned(), support::item(&map, *place));
    Ok(Found {
        asked,
        answer,
        elements: named.union(&more).map(about).collect(),
        evidence: sources.iter().map(item).collect(),
        notes,
        problems: check_processes(records),
    })
}

/// A question, its answer, and whether the answer tells the evidence of each record that it names.
type Answered = Result<(Value, Vec<Value>, bool), QueryError>;

/// The work on one question.
struct Asking<'a, 'b> {
    map: &'b Map<'a>,
    /// The records that the answer is about.
    named: BTreeSet<Place>,
    notes: Vec<String>,
}

impl Asking<'_, '_> {
    /// Notes the records at the two ends of each way.
    fn name(&mut self, told: &[Value]) {
        for way in told {
            for end in ["from", "to", "exception", "activity"] {
                let place = way[end].as_str().and_then(|name| self.map.find(name).ok());
                self.named.extend(place);
            }
        }
    }

    /// Notes the ways of which the records do not say when they are taken.
    fn open(&mut self, told: &[Value]) {
        for way in told.iter().filter(|way| way["is_not_stated"] == true) {
            let part = |name: &str| way[name].as_str().unwrap_or_default();
            let from = [part("activity"), part("from")];
            let from = from.into_iter().find(|name| !name.is_empty());
            let (from, to) = (from.unwrap_or_default(), part("to"));
            let note = format!("the records do not say when {to} comes after {from}");
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
        }
    }

    fn next(&mut self, element: &str, outcome: Option<&str>, steps: usize) -> Answered {
        let place = self.map.find_step(element)?;
        let name = self.map.label(place);
        let mut first = ways(self.map, &Spot::at(place));
        let mut asked = json!({"ask": "next", "element": name, "steps": steps});
        if let Some(label) = outcome {
            asked["outcome"] = json!(label);
            let known = first.iter().filter_map(|way| way.told["outcome"].as_str());
            let known: Vec<String> = known.map(str::to_owned).collect();
            first.retain(|way: &Way| way.has_outcome(label));
            if first.is_empty() {
                let known = match known.join(", ") {
                    none if none.is_empty() => "none".to_owned(),
                    known => known,
                };
                return Err(QueryError::Outcome {
                    name: name.to_owned(),
                    label: label.to_owned(),
                    known,
                });
            }
        }
        if first.is_empty() {
            self.notes
                .push(if self.map.is_kind(place, "process-event") {
                    format!("{name} is an end of the process, and nothing follows it")
                } else {
                    format!("the records do not say what follows {name}")
                });
        }
        let answer = paths::next(self.map, first, place, steps);
        self.named.insert(place);
        self.name(&answer);
        self.open(&answer);
        Ok((asked, answer, true))
    }

    fn paths(&mut self, from: &str, to: &str, limit: usize) -> Answered {
        let (start, goal) = (self.map.find_step(from)?, self.map.find_step(to)?);
        let (from, to) = (self.map.label(start), self.map.label(goal));
        let (answer, is_cut) = paths::paths(self.map, start, goal, limit);
        if is_cut {
            let note = format!("there are more than {limit} paths; these are the shortest");
            self.notes.push(note);
        }
        if answer.is_empty() && !is_cut {
            self.notes
                .push(format!("no path leads from {from} to {to}"));
        }
        self.named.extend([start, goal]);
        for path in &answer {
            let ways = path["ways"].as_array().map_or(&[][..], Vec::as_slice);
            self.name(ways);
            self.open(ways);
        }
        let asked = json!({"ask": "paths", "from": from, "to": to, "limit": limit});
        Ok((asked, answer, true))
    }

    fn steps(&mut self, process: Option<&str>, who: &Who) -> Answered {
        let process = self.map.find_process(process)?;
        let mut asked = json!({"ask": "steps", "process": self.map.label(process)});
        let rows = people::rows(self.map, process);
        let mut answer = Vec::new();
        let mut open = Vec::new();
        let (person, is_theirs) = match who {
            Who::Everybody => (None, false),
            Who::By(name) => (Some(self.map.find(name)?), true),
            Who::NotBy(name) => (Some(self.map.find(name)?), false),
        };
        if let Some(person) = person {
            let option = if is_theirs { "by" } else { "not_by" };
            asked[option] = json!(self.map.label(person));
            self.named.insert(person);
        }
        for row in &rows {
            let by = self.map.performers(row.step);
            let is_open = person.is_some() && self.map.is_open(row.step);
            if is_open && !open.contains(&row.step) {
                open.push(row.step);
            }
            let is_wanted = person.is_none_or(|person| {
                by.contains(&person) == is_theirs && (is_open || !by.is_empty())
            });
            if !is_wanted {
                continue;
            }
            let mut told = row.told(self.map);
            join(
                &mut told,
                if is_open {
                    json!({"is_not_stated": true})
                } else {
                    json!({})
                },
            );
            self.named.insert(row.step);
            answer.push(told);
        }
        if let Some(person) = person.filter(|_| answer.is_empty()) {
            let (name, does) = (
                self.map.label(person),
                if is_theirs { "does" } else { "does not do" },
            );
            let note = format!("there is no step that {name} {does}");
            self.notes.push(note);
        }
        if !open.is_empty() {
            let names = self.map.labels(&open);
            let steps = if names.len() == 1 { "step" } else { "steps" };
            self.notes.push(format!(
                "for {} {steps} the records do not say who does it: {}",
                names.len(),
                names.join(", ")
            ));
        }
        self.undescribed(&rows);
        Ok((asked, answer, false))
    }

    fn nested(&mut self, process: Option<&str>) -> Answered {
        let process = self.map.find_process(process)?;
        let name = self.map.label(process);
        let rows = people::rows(self.map, process);
        let answer = people::nested(self.map, &rows);
        self.named.insert(process);
        let inside = rows.iter().filter(|row| !row.within.is_empty());
        self.named.extend(inside.map(|row| row.step));
        let callers = rows.iter().flat_map(|row| row.within.iter());
        self.named.extend(callers);
        if answer.is_empty() {
            let note = format!("no activity of {name} has a subprocess");
            self.notes.push(note);
        }
        self.undescribed(&rows);
        Ok((json!({"ask": "nested", "process": name}), answer, false))
    }

    /// Notes the subprocesses that the records only name.
    fn undescribed(&mut self, rows: &[Row]) {
        for step in people::undescribed(self.map, rows) {
            let name = self.map.label(step);
            let note = format!("{name} is a subprocess, but no record describes it");
            self.notes.push(note);
        }
    }

    fn affects(&mut self, element: &str) -> Answered {
        let place = self.map.find(element)?;
        let name = self.map.label(place);
        let found = affects::affects(self.map, place);
        self.named.insert(place);
        self.named.extend(found.iter().map(|(place, _)| *place));
        if found.is_empty() {
            let note = format!("no link or attribute of the records leads to {name}");
            self.notes.push(note);
        }
        let answer = found.into_iter().map(|(_, told)| told).collect();
        Ok((json!({"ask": "affects", "element": name}), answer, false))
    }

    fn evidence(&mut self, element: &str) -> Answered {
        let place = self.map.find(element)?;
        let name = self.map.label(place);
        self.named.insert(place);
        if self.map.to(place, "evidenced-by").is_empty() {
            self.notes.push(format!("no evidence supports {name}"));
        }
        let answer = vec![support::support(self.map, place)];
        Ok((json!({"ask": "evidence", "element": name}), answer, true))
    }
}
