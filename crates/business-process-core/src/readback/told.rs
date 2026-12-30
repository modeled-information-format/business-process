//! What the text says about one step, exception or rule.

use std::collections::BTreeSet;

use serde_json::Value;

use super::ReadBack;
use super::steps::{after, leads_to};
use super::words::{item, line, mark, name, row, sentence, shown, texts, title};
use crate::compare::names_nobody;
use crate::records::Record;

/// One line of the text and the lines below it.
#[derive(Debug, Default)]
pub(super) struct Told {
    pub(super) text: String,
    pub(super) more: Vec<Self>,
}

impl Told {
    pub(super) fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            more: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, text: impl Into<String>) {
        self.more.push(Self::new(text));
    }

    /// Adds what a field says, if it says something.
    fn add_field(&mut self, before: &str, text: &str) {
        if !text.trim().is_empty() {
            self.add(format!("{before} {}", sentence(text)));
        }
    }

    /// Adds these words in one row, if there are any.
    fn add_row(&mut self, before: &str, words: &[String]) {
        if !words.is_empty() {
            self.add(format!("{before} {}.", words.join(", ")));
        }
    }

    /// Writes the line behind its `sign`, and below it the others.
    pub(super) fn write(&self, sign: &str, depth: usize, to: &mut String) {
        to.push_str(&" ".repeat(depth));
        to.push_str(sign);
        to.push_str(&shown(&self.text));
        to.push('\n');
        for more in &self.more {
            more.write("- ", depth + sign.len(), to);
        }
    }
}

/// How an activity is done.
fn way(activity: &Record) -> &'static str {
    match activity.text("activity_type") {
        "manual" => "It is done by hand, without a system.",
        "user" => "It is done by a person in a system.",
        "service" => "A program does it, without a person.",
        "rule" => "A decision table gives the answer.",
        "model-call" => "One call of an AI model does it.",
        "agent" => "An AI agent does it.",
        "subprocess" => "It has steps of its own.",
        _ => "",
    }
}

impl<'a> ReadBack<'a> {
    /// The names of those that a link leads to, but not of a stand-in for nobody.
    pub(super) fn names(&self, from: &Record, link: &str) -> Vec<String> {
        let all = self.records.targets(from, link).into_iter();
        let all = all.filter(|one| !names_nobody(one)).map(name);
        let mut seen = BTreeSet::new();
        all.filter(|name| !name.is_empty() && seen.insert(name.clone()))
            .collect()
    }

    pub(super) fn step(&self, step: &'a Record) -> Told {
        let title = sentence(&title(step));
        let before = match (step.kind(), step.text("event_position")) {
            ("process-event", "start") => "It starts with this: ",
            ("process-event", _) => "This happens: ",
            _ => "",
        };
        let mut told = Told::new(format!("{before}{title} {}", mark(step)));
        if step.text("status") == "retired" {
            told.add("The record of this step is retired.");
        }
        match step.kind() {
            "process-activity" => self.activity(step, &mut told),
            "decision-point" => self.decision(step, &mut told),
            _ => told.add_field("This is when:", step.text("timing")),
        }
        for (exception, of) in &self.exceptions {
            if of.contains(&step.path.as_str()) {
                let before = "Something else can happen here:";
                told.more.push(self.exception(exception, before, step));
            }
        }
        if step.list("outcomes").is_empty() {
            let next = after(self.records, step).into_iter();
            next.for_each(|next| told.add(self.next(step, next)));
        }
        told
    }

    fn activity(&self, step: &Record, told: &mut Told) {
        match self.names(step, "activity-performed-by").as_slice() {
            [] => {},
            [one] => told.add(format!("{one} does this.")),
            all => told.add(format!("{} do this.", row(all, "and"))),
        }
        let inner = self.records.targets(step, "decomposed-as");
        for process in &inner {
            let name = sentence(&name(process));
            told.add(format!(
                "It has steps of its own, in this process: {name} {}",
                mark(process)
            ));
        }
        let way = way(step);
        if !way.is_empty() && (inner.is_empty() || step.text("activity_type") != "subprocess") {
            told.add(way);
        }
        told.add_row("It uses this:", &self.names(step, "supported-by-system"));
        let needs = self.things(step, "work_inputs", "consumes-information");
        told.add_row("It needs this:", &needs);
        let how = texts(step.list("instructions"));
        if !how.is_empty() {
            let how = how.iter().map(|one| Told::new(sentence(one)));
            told.more.push(Told {
                text: "This is how:".to_owned(),
                more: how.collect(),
            });
        }
        for output in step.list("work_outputs") {
            told.add(format!("It gives this: {}.", item(output)));
            let done = output["done_when"].as_str().unwrap_or_default();
            told.add_field("That is done when this is true:", done);
        }
        if step.list("work_outputs").is_empty() {
            told.add_row("It gives this:", &self.names(step, "produces-information"));
        }
        undo(step, told);
    }

    /// The items of a field, or else the names that a link leads to.
    fn things(&self, step: &Record, field: &str, link: &str) -> Vec<String> {
        let listed: Vec<String> = step.list(field).iter().map(item).collect();
        if listed.is_empty() {
            self.names(step, link)
        } else {
            listed
        }
    }

    fn decision(&self, step: &Record, told: &mut Told) {
        match self.names(step, "decided-by").as_slice() {
            [] => {},
            [one] => told.add(format!("{one} decides this.")),
            all => told.add(format!("{} decide this.", row(all, "and"))),
        }
        if step.entity()["judgment_needed"] == true {
            told.add("It takes judgment.");
        }
        let needs = self.names(step, "consumes-information");
        told.add_row("It needs this:", &needs);
        let is_join = step.text("direction") == "join";
        told.add(match (is_join, step.text("gateway_kind")) {
            (true, "parallel") => "This waits until every way that leads here is done.",
            (true, "inclusive") => "This waits until every way that was taken is done.",
            (true, _) => "The ways come together here.",
            (false, "parallel") => "All of these ways are taken at the same time.",
            (false, "inclusive") => "One or more of these ways are taken.",
            (false, "event-based") => "What happens first decides which of these ways is taken.",
            (false, _) => "One of these ways is taken.",
        });
        let to = after(self.records, step);
        for outcome in step.list("outcomes") {
            let label = line(outcome["label"].as_str().unwrap_or_default());
            let mut to = to.iter();
            let next = to.find(|to| leads_to(outcome, to));
            let next = next.map(|next| self.next(step, next)).unwrap_or_default();
            let condition = outcome["condition"].as_str();
            let text = match condition.filter(|text| !text.trim().is_empty()) {
                Some(condition) => format!("{label}: {}", sentence(condition)),
                None if outcome["is_default"] == true => format!("{label}: In every other case."),
                None => sentence(&label),
            };
            told.add(format!("{text} {next}").trim_end());
        }
    }

    /// What comes after a step, or after one of its outcomes.
    fn next(&self, from: &Record, to: &Record) -> String {
        if from.path == to.path {
            return "Then it is done again.".to_owned();
        }
        if let Some(number) = self.steps.number(to) {
            return if self.steps.goes_back(from, to) {
                format!("Then it goes back to step {number}.")
            } else {
                format!("Then comes step {number}.")
            };
        }
        let before = if self.steps.ends.iter().any(|end| end.path == to.path) {
            "Then the process ends with this:"
        } else {
            "Then comes this, outside this process:"
        };
        format!("{before} {} {}", sentence(&title(to)), mark(to))
    }

    /// `at` is the record with which it is told.
    pub(super) fn exception(&self, exception: &Record, before: &str, at: &Record) -> Told {
        let title = sentence(&name(exception));
        let mut told = Told::new(format!("{before} {title} {}", mark(exception)));
        told.add_field("You see it by this:", exception.text("detected_when"));
        told.add_field("This is done then:", exception.text("handling"));
        let by = self.records.targets(exception, "handled-by-activity");
        let (here, by): (Vec<&Record>, Vec<&Record>) =
            by.into_iter().partition(|by| by.path == at.path);
        // What is done then says it already, if it is known
        if !here.is_empty() && exception.text("handling").trim().is_empty() {
            told.add("This step deals with it.");
        }
        for by in by {
            let other = || format!("This deals with it: {} {}", sentence(&name(by)), mark(by));
            let step = |number| format!("Step {number} deals with it.");
            told.add(self.steps.number(by).map_or_else(other, step));
        }
        told.add_field("This is why:", exception.text("reason"));
        told.add_field("This is how often:", exception.text("frequency_estimate"));
        match exception.text("sanctioned") {
            "yes" => told.add("The owner of the process accepts this."),
            "no" => told.add("The owner of the process does not accept this."),
            _ => {},
        }
        told
    }

    pub(super) fn rule(&self, rule: &Record) -> Told {
        let said = texts(rule.list("statements"));
        let said: Vec<String> = said.iter().map(|one| sentence(one)).collect();
        let mut told = Told::new(format!("{} {}", said.join(" "), mark(rule)));
        if rule.text("status") == "proposed" {
            told.add("It is only proposed so far.");
        }
        let about = self.governed(rule);
        if about.iter().any(|one| one.path == self.definition.path) {
            told.add("It is about the whole process.");
        }
        let numbers = about.iter().filter_map(|one| self.steps.number(one));
        let mut numbers: Vec<usize> = numbers.collect();
        numbers.sort_unstable();
        numbers.dedup();
        let numbers: Vec<String> = numbers.iter().map(ToString::to_string).collect();
        match numbers.as_slice() {
            [] => {},
            [one] => told.add(format!("It is about step {one}.")),
            all => told.add(format!("It is about steps {}.", row(all, "and"))),
        }
        for one in about {
            if one.path != self.definition.path && self.steps.number(one).is_none() {
                let title = sentence(&title(one));
                told.add(format!("It is about this: {title} {}", mark(one)));
            }
        }
        told.add_field("It comes from this:", rule.text("authority"));
        match rule.text("hardness") {
            "hard" => told.add("It has no exception."),
            "firm" => told.add("An exception has to be approved."),
            "soft" => told.add("It is a preference."),
            _ => {},
        }
        let path = rule.text("exception_path");
        told.add_field("This is the way to an exception:", path);
        told
    }
}

fn undo(step: &Record, told: &mut Told) {
    let method = step.text("undo_method");
    let has_method = !method.trim().is_empty();
    match step.entity()["reversible"].as_bool() {
        Some(false) if has_method => {
            let method = sentence(method);
            told.add(format!("It cannot be undone. This helps then: {method}"));
        },
        Some(false) => told.add("It cannot be undone."),
        _ if has_method => told.add_field("It can be undone like this:", method),
        Some(true) => told.add("It can be undone."),
        None => {},
    }
}

/// Whether the record says when this is the outcome.
pub(super) fn has_condition(outcome: &Value) -> bool {
    let condition = outcome["condition"].as_str().unwrap_or_default();
    !condition.trim().is_empty() || outcome["is_default"] == true
}
