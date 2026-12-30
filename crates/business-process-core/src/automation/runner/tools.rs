//! Simulated tools. The program holds no way to a real one.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::RunError;
use super::journal::private;
use crate::automation::sheet::is_operation;

/// What a tool answers.
#[derive(Debug)]
pub(super) enum Answer {
    /// It is done, and gave this.
    Gives(Map<String, Value>),
    /// It is not done, and nothing was changed.
    Failed,
    /// Nobody knows whether it was done.
    Nothing,
}

/// Tools that answer from a file, and note each use in another one.
#[derive(Debug)]
pub struct Simulated {
    operations: Vec<Value>,
    uses: PathBuf,
}

const PLACE: &str = "the tools";

impl Simulated {
    /// Reads the answers. Each use is noted in the file `uses`.
    ///
    /// # Errors
    ///
    /// Fails if the tools are not simulated, or if an answer has a wrong form.
    pub fn new(from: &Value, uses: &Path) -> Result<Self, RunError> {
        let kind = from["kind"].as_str().unwrap_or("nothing");
        if kind != "simulated" {
            let reason = format!("have the kind {kind}, and only simulated ones can be used");
            return Err(RunError::unusable(PLACE, &reason));
        }
        let operations = from["operations"].as_array().cloned().unwrap_or_default();
        for one in &operations {
            let answers = one["answers"].as_array().map_or(&[][..], Vec::as_slice);
            if answers.is_empty() || !answers.iter().all(is_answer) {
                let reason = format!(
                    "need `answers` for {}: each {{\"gives\": {{}}}}, {{\"failed\": true}} or {{\"nothing\": true}}",
                    one["operation"]
                );
                return Err(RunError::unusable(PLACE, &reason));
            }
        }
        Ok(Self {
            operations,
            uses: uses.to_owned(),
        })
    }

    /// Fails if one of the operations has no answer that fits every case.
    pub(super) fn has_all(&self, rules: &[Value]) -> Result<(), RunError> {
        let mut permitted = rules
            .iter()
            .filter(|rule| rule["rule"].as_str() == Some("permit"));
        let has = |rule: &&Value| {
            let mut all = self.operations.iter();
            all.any(|one| is_operation(one, rule) && one["case"].is_null())
        };
        permitted.find(|rule| !has(rule)).map_or(Ok(()), |rule| {
            let reason = format!(
                "have no answer for {} in {} without a `case`",
                rule["operation"], rule["tool"]
            );
            Err(RunError::unusable(PLACE, &reason))
        })
    }

    /// Uses a tool. It was used `earlier` times for the same in this case.
    pub(super) fn use_it(&self, action: &Value, earlier: usize) -> Answer {
        let fits = |one: &&Value| is_operation(one, action);
        let mine = |one: &&Value| one["case"] == action["case"];
        let mut all = self.operations.iter().filter(fits);
        let own = self.operations.iter().filter(fits).find(mine);
        let Some(one) = own.or_else(|| all.find(|one| one["case"].is_null())) else {
            return Answer::Nothing;
        };
        let answers = one["answers"].as_array().map_or(&[][..], Vec::as_slice);
        let Some(answer) = answers.get(earlier).or_else(|| answers.last()) else {
            return Answer::Nothing;
        };
        wait(&answer["waits_before"]);
        if self.note(action).is_err() {
            return Answer::Failed;
        }
        wait(&answer["waits_after"]);
        if let Some(gives) = answer["gives"].as_object() {
            return Answer::Gives(gives.clone());
        }
        [Answer::Nothing, Answer::Failed]
            .into_iter()
            .nth(usize::from(answer["failed"] == true))
            .unwrap_or(Answer::Nothing)
    }

    fn note(&self, action: &Value) -> std::io::Result<()> {
        let mut file = private(&self.uses, true)?;
        file.write_all(format!("{action}\n").as_bytes())?;
        file.sync_data()
    }
}

fn is_answer(one: &Value) -> bool {
    one["gives"].is_object() || one["failed"] == json!(true) || one["nothing"] == json!(true)
}

/// Waits some seconds, or until a file is there, so that a test can do something at this place.
pub(super) fn wait(seconds: &Value) {
    if let Some(file) = seconds.as_str() {
        // Not without end, if whoever should make the file has died
        let mut rounds = 0..6000;
        while !Path::new(file).exists() && rounds.next().is_some() {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    if let Some(seconds) = seconds.as_u64() {
        std::thread::sleep(Duration::from_secs(seconds));
    }
}
