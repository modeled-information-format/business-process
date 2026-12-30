//! Carries out the generated workflow of an approved automation. A worker only proposes. The gate
//! checks each action, and nothing else has a way to a tool.

mod error;
mod gate;
mod journal;
mod person;
mod state;
mod tools;
mod worker;

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

pub use error::RunError;
pub use gate::Source;
pub use person::Person;
pub use tools::Simulated;
pub use worker::{Answers, Request, Worker};

use super::controls::{is_empty, known};
use super::generate;
use super::sheet::Sheet;
use gate::{Gate, end};
use journal::Journal;
use state::{Since, State, cases, state, stopped};
use worker::{Proposal, read};

/// How often an action is tried in all.
const TRIES: usize = 3;
/// How many proposals for one step may be refused.
const REFUSALS: usize = 3;
/// How many readings a worker may ask for beside the steps, before the next step is done.
const BESIDE: usize = 10;

/// Carries out the cases of one log.
#[derive(Debug)]
pub struct Runner<W> {
    source: Source,
    gate: Gate,
    journal: Journal,
    worker: W,
    instructions: String,
    /// Held as long as this runner works, so that no second one does.
    _only: File,
}

/// What a case needs next.
enum Turn {
    Act(Value),
    Ask {
        request: Request,
        action: Value,
        is_agent: bool,
    },
    End(&'static str, &'static str),
}

impl<W: Worker> Runner<W> {
    /// Opens the log, and holds `workflow` against what the records give now.
    ///
    /// # Errors
    ///
    /// Fails if something cannot be used, if the workflow is out of date, or if another runner works
    /// with this log. Nothing was done then.
    pub fn open(
        source: Source,
        workflow: &str,
        log: &Path,
        tools: Simulated,
        worker: W,
    ) -> Result<Self, RunError> {
        let instructions = source.with(|sheet, problems| {
            let made = generate(sheet, problems)?;
            let text = |name: &str| {
                let mut all = made.iter();
                all.find(|one| one.0 == name).map(|one| one.1.clone())
            };
            if text("workflow.json").as_deref() != Some(workflow) {
                return Err(RunError::OutOfDate);
            }
            tools.has_all(sheet.record.list("tool_rules"))?;
            Ok(text("instructions.md").unwrap_or_default())
        })?;
        Ok(Self {
            _only: only(log)?,
            journal: Journal::open(log, true)?,
            gate: Gate::new(source.clone(), tools),
            source,
            worker,
            instructions,
        })
    }

    /// Begins these cases. One that the log has already in the same form stays as it is.
    ///
    /// # Errors
    ///
    /// Fails if one has a wrong form, or if the log has it with other content. None has begun then.
    pub fn begin(&mut self, starts: &[Value]) -> Result<(), RunError> {
        let made_from = self.source.with(|sheet, _| Ok(sheet.made_from()))?;
        self.journal.locked(|log| {
            if stopped(log.events(), None).is_some() {
                return Ok(());
            }
            for (case, mut start) in new_cases(log.events(), starts)? {
                start.insert("made_from".to_owned(), json!(made_from));
                log.add("started", Some(case), &start)?;
            }
            Ok(())
        })
    }

    /// Goes on with every case until each has ended, waits for a person, or is stopped.
    ///
    /// # Errors
    ///
    /// Fails if the log cannot be written, or if the records cannot be read any more. The log shows what
    /// was done until then.
    pub fn go(&mut self) -> Result<(), RunError> {
        loop {
            let before = self.journal.events().len();
            for case in cases(self.journal.events()) {
                self.go_on(&case)?;
            }
            // A person may have decided on one of the first cases in the meantime
            self.journal.locked(|_| Ok(()))?;
            if self.journal.events().len() == before {
                return Ok(());
            }
        }
    }

    fn go_on(&mut self, case: &str) -> Result<(), RunError> {
        while self.turn(case)? {}
        Ok(())
    }

    /// What each case came to, as [`Person::show`] gives it.
    ///
    /// # Errors
    ///
    /// Fails if the records cannot be read any more.
    pub fn show(&self) -> Result<Value, RunError> {
        person::show(&self.source, &self.journal, None)
    }

    /// One thing in a case. Says whether there may be more to do.
    fn turn(&mut self, case: &str) -> Result<bool, RunError> {
        self.journal.locked(|_| Ok(()))?;
        let log = self.journal.events();
        let turn = match state(log, case) {
            State::Again(action) => self.source.with(|sheet, _| {
                let steps = sheet.record.list("workflow_steps");
                let tries = Since::of(steps, log, case).tries(&action);
                Ok(if tries >= TRIES {
                    Turn::End("handed-over", "it did not work in three tries")
                } else {
                    Turn::Act(action)
                })
            })?,
            State::Next => self
                .source
                .with(|sheet, _| Ok(next(sheet, log, case, &self.instructions)))?,
            _ => return Ok(false),
        };
        match turn {
            Turn::Act(action) => self.gate.act(&mut self.journal, &action)?,
            Turn::End(kind, why) => end(&mut self.journal, case, kind, &reason(why))?,
            Turn::Ask {
                request,
                action,
                is_agent,
            } => self.ask(case, &request, action, is_agent)?,
        }
        Ok(true)
    }

    fn ask(
        &mut self,
        case: &str,
        request: &Request,
        mut action: Value,
        is_agent: bool,
    ) -> Result<(), RunError> {
        let answer = self.worker.propose(request);
        match answer.and_then(|answer| read(&answer, is_agent)) {
            Ok(Proposal::Action(parts)) => {
                merge(&mut action, parts);
                self.gate.act(&mut self.journal, &action)
            },
            Ok(Proposal::HandOver(why)) => {
                let mut more = reason("the worker gave it to a person");
                more.insert("says".to_owned(), json!(why));
                end(&mut self.journal, case, "handed-over", &more)
            },
            Err(says) => {
                let mut more = reason("no-proposal");
                more.insert("says".to_owned(), json!(says));
                end(&mut self.journal, case, "refused", &more)
            },
        }
    }
}

/// Adds to an action what the worker says. For another operation than the next step only that counts,
/// because the known inputs are those of the next step.
fn merge(action: &mut Value, mut parts: Map<String, Value>) {
    let own = parts.remove("inputs");
    let is_other = parts.iter().any(|(name, value)| action[name] != *value);
    if is_other {
        action["inputs"] = json!({});
    }
    for (name, value) in parts {
        action[&name] = value;
    }
    if let (Some(all), Some(Value::Object(own))) = (action["inputs"].as_object_mut(), own) {
        all.extend(own);
    }
}

/// What the next step of a case needs.
fn next(sheet: &Sheet<'_>, log: &[Value], case: &str, instructions: &str) -> Turn {
    let steps = sheet.record.list("workflow_steps");
    let Some(step) = super::controls::open_step(sheet, log, case) else {
        return Turn::End("finished", "every step is done");
    };
    let since = Since::of(steps, log, case);
    let refusals = since.refusals();
    if refusals.len() >= REFUSALS {
        return Turn::End("handed-over", "three proposals were refused");
    }
    if since.beside() >= BESIDE {
        return Turn::End("handed-over", "ten readings did not lead to the next step");
    }
    let known = known(sheet, log.iter().filter(|one| one["case"] == case));
    let names = step["inputs"].as_array().into_iter().flatten();
    let names: Vec<&str> = names.filter_map(Value::as_str).collect();
    let has = |name: &str| known.get(name).filter(|value| !is_empty(value)).cloned();
    let inputs = names
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), has(name)?)));
    let inputs: Map<String, Value> = inputs.collect();
    let action = json!({"case": case, "tool": step["tool"], "operation": step["operation"], "inputs": inputs});
    // Only a result of the work can be proposed. Anything else that is missing would be invented
    let wanted = names
        .iter()
        .filter(|name| has(name).is_none() && sheet.is_result(name));
    let wanted: Map<String, Value> = wanted
        .map(|name| ((*name).to_owned(), json!(sheet.allowed(name))))
        .collect();
    let is_agent = sheet.record.text("execution_type") == "agent";
    // Without approved records, the gate refuses the action anyway
    if sheet.not_ready().is_some() || (wanted.is_empty() && !is_agent) {
        return Turn::Act(action);
    }
    let about = json!({
        "case": case,
        "instructions": instructions,
        "step": step,
        "known": known,
        "wanted": wanted,
        "asked_before": refusals.len(),
        "refused_because": refusals,
    });
    Turn::Ask {
        request: Request { about },
        action,
        is_agent,
    }
}

fn reason(why: &str) -> Map<String, Value> {
    Map::from_iter([("why".to_owned(), json!(why))])
}

/// The cases that the log does not have yet, each with what is known at its start.
fn new_cases<'a>(log: &[Value], starts: &'a [Value]) -> Result<Vec<Start<'a>>, RunError> {
    let mut new: Vec<Start<'_>> = Vec::new();
    for (number, start) in starts.iter().enumerate() {
        let (case, start) = usable_start(start, number + 1)?;
        let mut all = log.iter();
        let old = all.find(|one| one["event"] == "started" && one["case"] == case);
        let old = old.and_then(Value::as_object);
        let old = old.or_else(|| Some(&new.iter().find(|one| one.0 == case)?.1));
        let Some(old) = old else {
            new.push((case, start));
            continue;
        };
        if !has_same_start(old, &start) {
            let reason = "began before with other content";
            return Err(RunError::unusable(&format!("the case {case}"), reason));
        }
    }
    Ok(new)
}

/// A case, and what is known at its start.
type Start<'a> = (&'a str, Map<String, Value>);

const START: [&str; 3] = ["after", "outcome", "known"];

/// The case, and what is known at its start.
fn usable_start(start: &Value, number: usize) -> Result<(&str, Map<String, Value>), RunError> {
    let wrong = |reason: &str| Err(RunError::unusable(&format!("start {number}"), reason));
    let Some(parts) = start.as_object() else {
        return wrong("is no JSON object");
    };
    let Some(case) = start["case"].as_str().filter(|case| !case.is_empty()) else {
        return wrong("has no case");
    };
    let is_other = |name: &&String| *name != "case" && !START.contains(&name.as_str());
    if let Some(other) = parts.keys().find(is_other) {
        return wrong(&format!("has `{other}`, which is no part of a start"));
    }
    if !start["known"].is_null() && !start["known"].is_object() {
        return wrong("has `known`, but it is no object");
    }
    let parts = parts.iter().filter(|(name, _)| *name != "case");
    let parts = parts.map(|(name, value)| (name.clone(), value.clone()));
    Ok((case, parts.collect()))
}

fn has_same_start(old: &Map<String, Value>, start: &Map<String, Value>) -> bool {
    START.iter().all(|name| {
        let of = |one: &Map<String, Value>| one.get(*name).cloned().unwrap_or_default();
        of(old) == of(start)
    })
}

/// Keeps every other runner away from this log. The system ends this if the runner dies.
fn only(log: &Path) -> Result<File, RunError> {
    let mut path = log.to_owned().into_os_string();
    path.push(".lock");
    let path = PathBuf::from(path);
    let file = File::create(&path).map_err(RunError::write(&path))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(RunError::Busy {
            path: log.to_owned(),
        }),
        Err(TryLockError::Error(source)) => Err(RunError::Write { path, source }),
    }
}
