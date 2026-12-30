//! What a person can do with the cases of a log: look, decide, stop, resume, and take one over.

use std::path::Path;

use serde_json::{Map, Value, json};

use super::RunError;
use super::gate::Source;
use super::journal::{Journal, Locked};
use super::state::{State, action, cases, code, state, stopped};
use crate::automation::controls::known;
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
        let journal = Journal::open(log, false)?;
        Ok(Self { source, journal })
    }

    /// Each case and where it stands, or only one. For one that waits also the action, its code, and what
    /// the approver has to see.
    ///
    /// # Errors
    ///
    /// Fails if the log does not have the case, or if the records cannot be read.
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
            let last = log.events().iter().rev().find(|one| {
                one["case"] == case && one["event"] != "stopped" && one["event"] != "resumed"
            });
            let asked = last.filter(|one| one["event"] == "asked").cloned();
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
    /// Fails if the log does not have the case.
    pub fn resume(&mut self, case: Option<&str>) -> Result<(), RunError> {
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
        self.journal.locked(|log| {
            has_case(log, case)?;
            let place = state(log.events(), case);
            if matches!(
                place,
                State::Finished | State::HandedOver(_) | State::Denied
            ) {
                return Err(no_fit(format!("the case {case} is over")));
            }
            log.add(
                "handed-over",
                Some(case),
                &super::reason("a person took it"),
            )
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
    source.with(|sheet, _| {
        let found: Vec<Value> = all.iter().map(|case| one(sheet, log, case)).collect();
        let is_finished = found.iter().all(|one| one["state"] == "finished");
        let stop = stopped(log, None);
        Ok(json!({
            "all_finished": is_finished && stop.is_none(),
            "stopped": stop,
            "cases": found,
            "notes": journal.notes(),
        }))
    })
}

fn one(sheet: &Sheet<'_>, log: &[Value], case: &str) -> Value {
    let mut found = json!({"case": case});
    let fallback = sheet.record.text("fallback");
    match state(log, case) {
        State::Finished => found["state"] = json!("finished"),
        State::Denied => {
            found["state"] = json!("handed over");
            found["why"] = json!("the approval was refused");
            found["fallback"] = json!(fallback);
        },
        State::HandedOver(why) => {
            found["state"] = json!("handed over");
            found["why"] = json!(why);
            found["fallback"] = json!(fallback);
        },
        State::Stopped(why) => {
            found["state"] = json!("stopped");
            found["why"] = json!(why);
        },
        State::Waiting(asked) => {
            let known = known(sheet, log.iter().filter(|one| one["case"] == case));
            let sees = sheet.record.entity()["approval"]["approver_sees"].as_array();
            let sees = sees.into_iter().flatten().filter_map(Value::as_str);
            let sees = sees.map(|name| {
                let own = &asked["inputs"][name];
                let value = known.get(name).filter(|_| own.is_null()).unwrap_or(own);
                (name.to_owned(), value.clone())
            });
            found["state"] = json!("waits for an approval");
            found["role"] = json!(approver(sheet));
            found["code"] = json!(code(&asked));
            found["action"] = action(&asked);
            found["approver_sees"] = Value::Object(sees.collect());
        },
        State::Again(_) | State::Next => found["state"] = json!("open"),
    }
    found
}
