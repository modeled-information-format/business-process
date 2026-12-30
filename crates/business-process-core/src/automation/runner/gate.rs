//! The only way to a tool. An action gets there after the approved records allowed it, and after
//! the log says that it began.

use std::path::PathBuf;

use serde_json::{Map, Value, json};

use super::RunError;
use super::journal::{Journal, Locked};
use super::state::{Since, State, state};
use super::tools::{Answer, Simulated};
use crate::automation::controls::{known, open_step};
use crate::automation::sheet::is_operation;
use crate::automation::{Sheet, check_action};
use crate::{Records, check_records};

/// How many readings a worker may ask for beside the steps, before the next step is done.
const BESIDE: usize = 10;

/// Where the approved records are. They are read again for each action.
#[derive(Debug, Clone)]
pub struct Source {
    /// The folder with the records.
    pub folder: PathBuf,
    /// The folder with their ontologies.
    pub ontologies: PathBuf,
    /// The `entity_id` of the automation.
    pub automation: String,
}

impl Source {
    /// Does something with the control sheet as it is now, and the problems of its records.
    pub(super) fn with<T>(
        &self,
        work: impl FnOnce(&Sheet<'_>, &[String]) -> Result<T, RunError>,
    ) -> Result<T, RunError> {
        let records = Records::read(&self.folder)?;
        let problems = check_records(&records, &self.ontologies)?;
        work(&Sheet::find(&records, &self.automation)?, &problems)
    }
}

/// Holds the tools. Nothing else has them.
#[derive(Debug)]
pub(super) struct Gate {
    source: Source,
    tools: Simulated,
}

impl Gate {
    pub const fn new(source: Source, tools: Simulated) -> Self {
        Self { source, tools }
    }

    /// Does an action if the records allow it now, and writes to the log what came of it. If they do not,
    /// it writes the refusal, or that a person is asked.
    pub fn act(&self, journal: &mut Journal, proposed: &Value) -> Result<(), RunError> {
        let case = proposed["case"].as_str().unwrap_or_default();
        let begun = journal.locked(|log| self.begin(log, case, proposed))?;
        let Some(begun) = begun else {
            return Ok(());
        };
        // Without the lock, so that a person can stop the rest while the tool works. From here to the
        // end nothing may fail but the log, because the tool may have changed something
        let answer = self.tools.use_it(&begun.action, begun.earlier);
        let mut end = proposed.as_object().cloned().unwrap_or_default();
        let kind = match answer {
            Answer::Gives(gives) => {
                let kept = gives.into_iter().filter(|(name, _)| begun.keeps.has(name));
                end.insert("outputs".to_owned(), Value::Object(kept.collect()));
                "done"
            },
            Answer::Failed => "failed",
            Answer::Nothing => "timed-out",
        };
        journal.locked(|log| log.add(kind, Some(case), &end))
    }

    /// Checks the action, and writes that it begins.
    fn begin(
        &self,
        log: &mut Locked<'_>,
        case: &str,
        proposed: &Value,
    ) -> Result<Option<Begun>, RunError> {
        let mut action = proposed.clone();
        action["at"] = json!(log.now().to_string());
        let (verdict, earlier, keeps, is_too_much) = self.source.with(|sheet, problems| {
            let steps = sheet.record.list("workflow_steps");
            let since = Since::of(steps, log.events(), case);
            let verdict = check_action(sheet, problems, log.events(), &action)?;
            let keeps = Keeps::of(sheet, log.events(), case, &action);
            let is_too_much = matches!(keeps, Keeps::New(_)) && since.beside() >= BESIDE;
            Ok((verdict.to_json(), since.tries(&action), keeps, is_too_much))
        })?;
        let parts = action.as_object().cloned().unwrap_or_default();
        if verdict["allowed"] != true {
            refuse(log, case, &parts, &verdict)?;
            return Ok(None);
        }
        if is_too_much {
            let why = super::reason("ten readings did not lead to the next step");
            log.add("handed-over", Some(case), &why)?;
            return Ok(None);
        }
        log.add("begun", Some(case), &parts)?;
        Ok(Some(Begun {
            action,
            earlier,
            keeps,
        }))
    }
}

/// An action that the log shows as begun.
struct Begun {
    action: Value,
    /// How often it was tried before.
    earlier: usize,
    keeps: Keeps,
}

/// Which outputs of a tool the case keeps.
enum Keeps {
    /// Those that the next step promises.
    Promised(Vec<String>),
    /// Those of an operation beside the steps. It can add to a case, but change nothing that it knows.
    New(Vec<String>),
}

impl Keeps {
    fn of(sheet: &Sheet<'_>, log: &[Value], case: &str, action: &Value) -> Self {
        let step = open_step(sheet, log, case).filter(|step| is_operation(step, action));
        if let Some(step) = step {
            let gives = step["gives"].as_array().into_iter().flatten();
            let gives = gives.filter_map(Value::as_str).map(ToOwned::to_owned);
            return Self::Promised(gives.collect());
        }
        let known = known(sheet, log.iter().filter(|one| one["case"] == case));
        Self::New(known.into_iter().map(|(name, _)| name).collect())
    }

    fn has(&self, name: &str) -> bool {
        match self {
            Self::Promised(names) => names.iter().any(|one| one == name),
            Self::New(known) => !known.iter().any(|one| one == name),
        }
    }
}

/// Writes what a refusal says to do.
fn refuse(
    log: &mut Locked<'_>,
    case: &str,
    action: &Map<String, Value>,
    verdict: &Value,
) -> Result<(), RunError> {
    let why = verdict["why"].as_str().unwrap_or_default();
    // Another program was faster: a person stopped it, or took the case
    if matches!(why, "stopped" | "case-ended") {
        return Ok(());
    }
    let then = verdict["then"].as_str().unwrap_or_default();
    if then == "ask" {
        return log.add("asked", Some(case), action);
    }
    let reason = [("why", &verdict["why"]), ("says", &verdict["says"])];
    let reason: Map<String, Value> = reason
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.clone()))
        .collect();
    let mut refused = action.clone();
    refused.extend(reason.clone());
    refused.insert("then".to_owned(), json!(then));
    log.add("refused", Some(case), &refused)?;
    match then {
        "hand-over" => log.add("handed-over", Some(case), &reason),
        "stop" => log.add("stopped", None, &reason),
        _ => Ok(()),
    }
}

/// Ends a case, unless something else happened in it since.
pub(super) fn end(
    journal: &mut Journal,
    case: &str,
    kind: &str,
    more: &Map<String, Value>,
) -> Result<(), RunError> {
    journal.locked(|log| match state(log.events(), case) {
        State::Next | State::Again(_) => log.add(kind, Some(case), more),
        _ => Ok(()),
    })
}
