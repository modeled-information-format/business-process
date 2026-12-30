//! What a person can do with the cases of a log: look, decide, stop, resume, and take one over.

use std::path::Path;

use serde_json::{Map, Value, json};

use super::RunError;
use super::gate::Source;
use super::journal::{Journal, Locked};
use super::state::{State, action, cases, code, state, stopped, waiting};
use crate::automation::controls::{half_finished, known};
use crate::automation::sheet::Sheet;

/// A person who looks at the log of a runner, or writes a decision into it. The runner may work at
/// the same time.
#[derive(Debug)]
pub struct Person {
    source: Source,
    journal: Journal,
}

impl Person {
    /// Opens the log.
    ///
    /// # Errors
    ///
    /// Fails if it is not there or cannot be used.
    pub fn open(source: Source, log: &Path) -> Result<Self, RunError> {
        let journal = super::opened(log, false, &source)?;
        Ok(Self { source, journal })
    }

    /// Each case and where it stands, or only one. For one that waits also the action, its code, and what
    /// the approver has to see.
    ///
    /// # Errors
    ///
    /// Fails if the log does not have the case. If the records cannot be used, `notes` says why, and what
    /// only they know is missing.
    pub fn show(&self, case: Option<&str>) -> Result<Value, RunError> {
        show(&self.source, &self.journal, case)
    }

    /// Approves the action that waits, or refuses it.
    ///
    /// # Errors
    ///
    /// Fails if the case does not wait, or if the code or the role does not fit.
    pub fn decide(
        &mut self,
        case: &str,
        code_of: &str,
        role: &str,
        is_approved: bool,
    ) -> Result<(), RunError> {
        let source = self.source.clone();
        self.journal.locked(|log| {
            has_case(log, case)?;
            // Also while everything is stopped, because nothing is done before it is resumed
            let asked = waiting(log.events(), case).cloned();
            let asked = asked.ok_or_else(|| no_fit(format!("the case {case} does not wait")))?;
            if code(&asked) != code_of {
                let reason = format!("{code_of} is not the code of the action that waits");
                return Err(no_fit(reason));
            }
            let needed = source.with(|sheet, _| Ok(approver(sheet)))?;
            if needed != role {
                return Err(no_fit(format!("{role} cannot decide this, only {needed}")));
            }
            let mut decision = action(&asked).as_object().cloned().unwrap_or_default();
            decision.insert("role".to_owned(), json!(role));
            let kind = if is_approved { "approved" } else { "denied" };
            log.add(kind, Some(case), &decision)
        })
    }

    /// Stops one case, or everything. Nothing begins after this returns.
    ///
    /// # Errors
    ///
    /// Fails if the log does not have the case.
    pub fn stop(&mut self, case: Option<&str>) -> Result<(), RunError> {
        self.turn(case, false)
    }

    /// Lets one case go on, or everything.
    ///
    /// # Errors
    ///
    /// Fails if the log does not have the case, or if the records cannot be used.
    pub fn resume(&mut self, case: Option<&str>) -> Result<(), RunError> {
        self.source.with(|_, _| Ok(()))?;
        self.turn(case, true)
    }

    fn turn(&mut self, case: Option<&str>, goes_on: bool) -> Result<(), RunError> {
        self.journal.locked(|log| {
            case.map_or(Ok(()), |case| has_case(log, case))?;
            if stopped(log.events(), case).is_some() != goes_on {
                return Ok(());
            }
            log.add(
                ["stopped", "resumed"][usize::from(goes_on)],
                case,
                &Map::new(),
            )
        })
    }

    /// Takes a case out of the automation.
    ///
    /// # Errors
    ///
    /// Fails if the log does not have the case, or if it is over.
    pub fn take(&mut self, case: &str) -> Result<(), RunError> {
        let source = self.source.clone();
        self.journal.locked(|log| {
            has_case(log, case)?;
            let place = state(log.events(), case);
            if matches!(
                place,
                State::Finished | State::HandedOver(_) | State::Denied
            ) {
                return Err(no_fit(format!("the case {case} is over")));
            }
            let mut more = super::reason("a person took it");
            // Also with faulty records, because a person may take a case for that reason
            let says = source.with(|sheet, _| Ok(half_finished(Some(sheet), log.events(), case)));
            let says = says.unwrap_or_else(|_| half_finished(None, log.events(), case));
            more.extend(says.map(|says| ("says".to_owned(), json!(says))));
            log.add("handed-over", Some(case), &more)
        })
    }
}

const fn no_fit(reason: String) -> RunError {
    RunError::NoFit { reason }
}

fn has_case(log: &Locked<'_>, case: &str) -> Result<(), RunError> {
    if cases(log.events()).iter().any(|one| one == case) {
        return Ok(());
    }
    Err(no_fit(format!("the log has no case {case}")))
}

fn approver(sheet: &Sheet<'_>) -> String {
    let role = &sheet.record.entity()["approval"]["approver_role"];
    role.as_str().unwrap_or_default().to_owned()
}

pub(super) fn show(
    source: &Source,
    journal: &Journal,
    only: Option<&str>,
) -> Result<Value, RunError> {
    let log = journal.events();
    let mut all = cases(log);
    all.retain(|case| only.is_none_or(|only| only == case));
    if let Some(case) = only.filter(|_| all.is_empty()) {
        return Err(no_fit(format!("the log has no case {case}")));
    }
    let stop = stopped(log, None);
    let view = |sheet: Option<&Sheet<'_>>, note: Option<String>| {
        let found: Vec<Value> = all.iter().map(|case| one(sheet, log, case)).collect();
        let is_finished = !found.is_empty() && found.iter().all(|one| one["state"] == "finished");
        let empty = found.is_empty().then(|| "the log has no case".to_owned());
        let notes = journal.notes().iter().chain(&note).chain(&empty);
        let notes: Vec<&String> = notes.collect();
        json!({
            "all_finished": is_finished && stop.is_none(),
            "stopped": stop,
            "cases": found,
            "notes": notes,
        })
    };
    match source.with(|sheet, _| Ok(view(Some(sheet), None))) {
        // Without a case or a stop there is nothing to show, and the automation may not exist
        Err(error) if all.is_empty() && stop.is_none() => Err(error),
        Err(error) => Ok(view(
            None,
            Some(format!("the records cannot be used: {error}")),
        )),
        shown => shown,
    }
}

fn one(sheet: Option<&Sheet<'_>>, log: &[Value], case: &str) -> Value {
    let mut found = json!({"case": case});
    let fallback = sheet.map(|sheet| sheet.record.text("fallback"));
    let mut hand_over = |why: &str| {
        found["state"] = json!("handed over");
        found["why"] = json!(why);
        found["fallback"] = json!(fallback);
    };
    let place = state(log, case);
    match &place {
        State::Finished => found["state"] = json!("finished"),
        State::Denied => hand_over("the approval was refused"),
        State::HandedOver(why) => hand_over(why),
        State::Stopped(why) => {
            found["state"] = json!("stopped");
            found["why"] = json!(why);
        },
        State::Waiting => found["state"] = json!("waits for an approval"),
        State::Again(_) | State::Next => found["state"] = json!("open"),
    }
    if let Some(says) = half_finished(sheet, log, case) {
        found["half_finished"] = json!(says);
    }
    // A person can decide while everything is stopped
    let is_open = matches!(place, State::Waiting | State::Stopped(_));
    if let Some(asked) = waiting(log, case).filter(|_| is_open) {
        found["role"] = json!(sheet.map(approver));
        found["code"] = json!(code(asked));
        found["action"] = action(asked);
        found["approver_sees"] = json!(sheet.map(|sheet| sees(sheet, log, asked)));
    }
    found
}

/// What the approver has to see. A value that nobody knows is null.
fn sees(sheet: &Sheet<'_>, log: &[Value], asked: &Value) -> Map<String, Value> {
    let known = known(sheet, log.iter().filter(|one| one["case"] == asked["case"]));
    let names = sheet.record.entity()["approval"]["approver_sees"].as_array();
    let names = names.into_iter().flatten().filter_map(Value::as_str);
    let sees = names.map(|name| {
        let own = &asked["inputs"][name];
        let value = known.get(name).filter(|_| own.is_null()).unwrap_or(own);
        (name.to_owned(), value.clone())
    });
    sees.collect()
}
