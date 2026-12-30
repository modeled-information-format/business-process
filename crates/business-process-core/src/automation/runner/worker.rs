//! What proposes an action. Nothing that it says is trusted, and it has no way to a tool.

use serde_json::{Map, Value};

use super::RunError;
use super::tools::wait;

/// What a worker is asked.
#[derive(Debug)]
pub struct Request {
    /// The case, the instructions, the step, what is known, what is wanted with its allowed values,
    /// and why earlier proposals for this step were refused.
    pub about: Value,
}

/// Proposes the next action of a case.
pub trait Worker {
    /// The answer as text. It should be a JSON object with `inputs`, or with `hand_over`.
    ///
    /// # Errors
    ///
    /// Fails with the reason if there is no answer.
    fn propose(&mut self, request: &Request) -> Result<String, String>;
}

impl<W: Worker + ?Sized> Worker for Box<W> {
    fn propose(&mut self, request: &Request) -> Result<String, String> {
        (**self).propose(request)
    }
}

/// A proposal that has the right form.
#[derive(Debug)]
pub(super) enum Proposal {
    /// Inputs, and for another operation than the next step also `tool` and `operation`.
    Action(Map<String, Value>),
    HandOver(String),
}

/// Reads an answer. Only an `agent` may name another operation.
pub(super) fn read(answer: &str, is_agent: bool) -> Result<Proposal, String> {
    let value: Value = serde_json::from_str(answer).map_err(|error| format!("no JSON: {error}"))?;
    let Value::Object(parts) = value else {
        return Err("no JSON object".to_owned());
    };
    if let Some(why) = parts.get("hand_over") {
        let is_one = parts.len() == 1;
        let why = why.as_str().filter(|_| is_one);
        let why = why.ok_or_else(|| "`hand_over` has to be a text, and alone".to_owned())?;
        return Ok(Proposal::HandOver(why.to_owned()));
    }
    let known: &[&str] = if is_agent {
        &["inputs", "tool", "operation"]
    } else {
        &["inputs"]
    };
    if let Some(other) = parts.keys().find(|name| !known.contains(&name.as_str())) {
        return Err(format!("`{other}` is no part of an answer"));
    }
    if !parts.get("inputs").is_some_and(Value::is_object) {
        return Err("`inputs` is no object".to_owned());
    }
    let is_text = |name: &str| {
        let text = parts.get(name).and_then(Value::as_str);
        text.is_some_and(|text| !text.is_empty())
    };
    if parts.len() > 1 && !(is_text("tool") && is_text("operation")) {
        return Err("`tool` and `operation` belong together, as text".to_owned());
    }
    Ok(Proposal::Action(parts))
}

/// A worker that reads its answers from a file. It serves tests, and needs no model.
#[derive(Debug)]
pub struct Answers {
    answers: Vec<Value>,
}

impl Answers {
    /// Reads the answers.
    ///
    /// # Errors
    ///
    /// Fails if they have a wrong form.
    pub fn new(from: &Value) -> Result<Self, RunError> {
        let kind = from["kind"].as_str().unwrap_or("nothing");
        if kind != "answers" {
            let reason =
                format!("has the kind {kind}, and only `answers` and `command` can be used");
            return Err(RunError::unusable("the worker", &reason));
        }
        let answers = from["steps"].as_array().cloned().unwrap_or_default();
        let is_right = |one: &Value| {
            let own = one["answers"].as_array().map_or(&[][..], Vec::as_slice);
            let is_whole = !own.is_empty() && own.iter().all(|one| !one["says"].is_null());
            is_whole && one["operation"].is_string()
        };
        if answers.is_empty() || !answers.iter().all(is_right) {
            let reason = "needs `steps`, each with `operation` and `answers`: [{\"says\": ...}]";
            return Err(RunError::unusable("the worker", reason));
        }
        Ok(Self { answers })
    }
}

impl Worker for Answers {
    fn propose(&mut self, request: &Request) -> Result<String, String> {
        let about = &request.about;
        let (tool, operation) = (&about["step"]["tool"], &about["step"]["operation"]);
        let is_tool = |one: &Value| one["tool"].is_null() || one["tool"] == *tool;
        let fits = |one: &&Value| one["operation"] == *operation && is_tool(one);
        let own = |one: &&Value| one["case"] == about["case"];
        let mut all = self.answers.iter().filter(fits);
        let found = self.answers.iter().filter(fits).find(own);
        let found = found.or_else(|| all.find(|one| one["case"].is_null()));
        let answers = found.and_then(|one| one["answers"].as_array());
        let earlier = about["asked_before"].as_u64().unwrap_or_default();
        let earlier = usize::try_from(earlier).unwrap_or(usize::MAX);
        let answer = answers.and_then(|all| all.get(earlier).or_else(|| all.last()));
        let answer = answer.ok_or_else(|| format!("there is no answer for {operation}"))?;
        wait(&answer["waits"]);
        // As a text, it may be something that is no answer at all
        Ok(answer["says"]
            .as_str()
            .map_or_else(|| answer["says"].to_string(), ToOwned::to_owned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_for_a_tool_is_not_used_for_another_one() {
        let step =
            |tool: &str| json!({"tool": tool, "operation": "Write", "answers": [{"says": tool}]});
        let from = json!({"kind": "answers", "steps": [step("Finance"), step("Archive")]});
        let mut worker = Answers::new(&from).unwrap();
        let about = json!({"case": "1", "step": {"tool": "Archive", "operation": "Write"}});
        assert_eq!(worker.propose(&Request { about }).unwrap(), "Archive");
    }
}
