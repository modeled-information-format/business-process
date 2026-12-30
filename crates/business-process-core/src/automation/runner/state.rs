//! What the log says about each case.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::automation::controls::is;
use crate::automation::sheet::is_operation;
use crate::log::hex;

/// Where a case stands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum State {
    Finished,
    /// A person has it, for this reason.
    HandedOver(String),
    Denied,
    /// Nothing is done until a person starts it again.
    Stopped(String),
    /// A person has to decide on this action.
    Waiting(Value),
    /// This action was approved, or it began and was not done.
    Again(Value),
    /// The next step.
    Next,
}

fn of_case<'a>(log: &'a [Value], case: &'a str) -> impl DoubleEndedIterator<Item = &'a Value> {
    log.iter()
        .filter(move |one| one["case"].as_str() == Some(case))
}

/// The cases, in the order in which they began.
pub(super) fn cases(log: &[Value]) -> Vec<String> {
    let began = log.iter().filter(|one| is(one, &["started"]));
    let mut found: Vec<String> = Vec::new();
    for case in began.filter_map(|one| one["case"].as_str()) {
        if !found.iter().any(|one| one == case) {
            found.push(case.to_owned());
        }
    }
    found
}

/// Why everything is stopped, or this case, if it is.
pub(super) fn stopped(log: &[Value], case: Option<&str>) -> Option<String> {
    let mut turns = log.iter().rev();
    let last =
        turns.find(|one| one["case"].as_str() == case && is(one, &["stopped", "resumed"]))?;
    let why = last["why"].as_str().unwrap_or("a person stopped it");
    is(last, &["stopped"]).then(|| why.to_owned())
}

pub(super) fn state(log: &[Value], case: &str) -> State {
    let ends = ["finished", "handed-over", "denied"];
    if let Some(end) = of_case(log, case).find(|one| is(one, &ends)) {
        return match end["event"].as_str() {
            Some("finished") => State::Finished,
            Some("denied") => State::Denied,
            _ => State::HandedOver(end["why"].as_str().unwrap_or_default().to_owned()),
        };
    }
    if let Some(why) = stopped(log, None).or_else(|| stopped(log, Some(case))) {
        return State::Stopped(why);
    }
    let last = of_case(log, case)
        .rev()
        .find(|one| !is(one, &["stopped", "resumed"]));
    match last {
        Some(one) if is(one, &["asked"]) => State::Waiting(one.clone()),
        Some(one) if is(one, &["approved", "begun", "failed", "timed-out"]) => {
            State::Again(action(one))
        },
        _ => State::Next,
    }
}

/// The action of an event, without what else the event says.
pub(super) fn action(event: &Value) -> Value {
    let parts = ["case", "tool", "operation", "inputs"].into_iter();
    let parts = parts.map(|name| (name.to_owned(), event[name].clone()));
    Value::Object(parts.collect::<Map<_, _>>())
}

/// A short code for an action that waits. The same action asked again has another one.
pub(super) fn code(asked: &Value) -> String {
    let digest = Sha256::digest(format!("{}{}", asked["at"], action(asked)));
    hex(&digest).chars().take(8).collect()
}

/// What happened in a case since its last step was done.
pub(super) struct Since<'a>(Vec<&'a Value>);

impl<'a> Since<'a> {
    pub fn of(steps: &[Value], log: &'a [Value], case: &'a str) -> Self {
        let mut next = steps.iter().peekable();
        let mut found = Vec::new();
        for event in of_case(log, case) {
            let is_done = is(event, &["done"]);
            if is_done && next.next_if(|step| is_operation(step, event)).is_some() {
                found.clear();
            } else {
                found.push(event);
            }
        }
        Self(found)
    }

    /// How often this operation began.
    pub fn tries(&self, action: &Value) -> usize {
        let begun = self.0.iter().filter(|one| is(one, &["begun"]));
        begun.filter(|one| is_operation(one, action)).count()
    }

    /// The reasons of the refusals.
    pub fn refusals(&self) -> Vec<&'a str> {
        let refused = self.0.iter().filter(|one| is(one, &["refused"]));
        refused
            .map(|one| one["why"].as_str().unwrap_or_default())
            .collect()
    }

    /// How many other operations were done beside the steps.
    pub fn beside(&self) -> usize {
        self.0.iter().filter(|one| is(one, &["done"])).count()
    }
}
