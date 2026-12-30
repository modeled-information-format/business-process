//! The only way to a tool. An action gets there after the approved records allowed it, and after
//! the log says that it began.

use std::path::PathBuf;

use serde_json::{Map, Value, json};

use super::RunError;
use super::journal::{Journal, Locked};
use super::state::{Since, State, state};
use super::tools::{Answer, Simulated};
use crate::automation::controls::known;
use crate::automation::sheet::is_operation;
use crate::automation::{Sheet, check_action};
use crate::{Records, check_records};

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
        let Some((action, earlier)) = begun else {
            return Ok(());
        };
        // Without the lock, so that a person can stop the rest while the tool works
        let answer = self.tools.use_it(&action, earlier);
        let mut end = proposed.as_object().cloned().unwrap_or_default();
        let kind = match answer {
            Answer::Gives(gives) => {
                let outputs = self.kept(journal, &action, gives)?;
                end.insert("outputs".to_owned(), Value::Object(outputs));
                "done"
            },
            Answer::Failed => "failed",
            Answer::Nothing => "timed-out",
        };
        journal.locked(|log| log.add(kind, Some(case), &end))
    }

    /// Checks the action, and writes that it begins. Gives it with the number of its earlier tries.
    fn begin(
        &self,
        log: &mut Locked<'_>,
        case: &str,
        proposed: &Value,
    ) -> Result<Option<(Value, usize)>, RunError> {
        let mut action = proposed.clone();
        action["at"] = json!(log.now().to_string());
        let (verdict, earlier) = self.source.with(|sheet, problems| {
            let steps = sheet.record.list("workflow_steps");
            let earlier = Since::of(steps, log.events(), case).tries(&action);
            let verdict = check_action(sheet, problems, log.events(), &action)?;
            Ok((verdict.to_json(), earlier))
        })?;
        let parts = action.as_object().cloned().unwrap_or_default();
        if verdict["allowed"] == true {
            log.add("begun", Some(case), &parts)?;
            return Ok(Some((action, earlier)));
        }
        refuse(log, case, &parts, &verdict)?;
        Ok(None)
    }

    /// The outputs that the step promises. What is no step can add to a case, but change nothing in it.
    fn kept(
        &self,
        journal: &Journal,
        action: &Value,
        gives: Map<String, Value>,
    ) -> Result<Map<String, Value>, RunError> {
        self.source.with(|sheet, _| {
            let mut steps = sheet.record.list("workflow_steps").iter();
            let step = steps.find(|step| is_operation(step, action));
            let of_case = journal.events().iter();
            let known = known(sheet, of_case.filter(|one| one["case"] == action["case"]));
            let promised = step.and_then(|step| step["gives"].as_array());
            let is_promised = |name: &String| {
                let mut promised = promised.into_iter().flatten();
                promised.any(|one| one.as_str() == Some(name))
            };
            let is_kept = |name: &String| match step {
                Some(_) => is_promised(name),
                None => !known.contains_key(name),
            };
            Ok(gives
                .into_iter()
                .filter(|(name, _)| is_kept(name))
                .collect())
        })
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
