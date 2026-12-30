//! The tests that an automation gets from its records.

use serde_json::{Map, Value, json};

use super::controls::check_action;
use super::sheet::{Sheet, is_operation};
use crate::outcomes::meets;
use crate::rules::shown;

/// The time of every event in a test.
const AT: &str = "2026-01-01T00:00:00Z";

/// Tests of the automation. Each of `controls` is a log and an action for `check-action`, with the
/// answer that it has to give. `not_tested` names the rules without an invented value for a test.
/// `whole_cases` are those of the record, which need the tools.
pub(super) fn tests(sheet: &Sheet<'_>, stamp: &Value, begins_after: &[Value]) -> Value {
    let mut tests = Tests {
        sheet,
        made_from: &stamp["made_from"],
        begins_after: begins_after.first().unwrap_or(&Value::Null),
        found: Vec::new(),
        untested: Vec::new(),
    };
    tests.steps();
    tests.permissions();
    tests.stop_rules();
    tests.approval();
    tests.duplicates();
    json!({
        "stamp": stamp,
        "controls": tests.found,
        "not_tested": tests.untested,
        "whole_cases": sheet.record.list("test_cases"),
    })
}

struct Tests<'a> {
    sheet: &'a Sheet<'a>,
    made_from: &'a Value,
    begins_after: &'a Value,
    found: Vec<Value>,
    untested: Vec<String>,
}

/// Invented values for a comparison: those of the test and their neighbours.
fn candidates(test: &Value) -> Vec<Value> {
    let limit = &test["value"];
    let limits = limit.as_array().cloned();
    let limits = limits.unwrap_or_else(|| vec![limit.clone()]);
    let mut found = vec![json!("test value")];
    for one in limits {
        if let Some(number) = one.as_f64() {
            found.extend([json!(number - 1.0), json!(number + 1.0)]);
        } else if let Some(is) = one.as_bool() {
            found.push(json!(!is));
        } else {
            found.extend([json!("0001-01-01"), json!("9999-12-31")]);
        }
        found.push(one);
    }
    found
}

impl<'a> Tests<'a> {
    fn list(&self, name: &str) -> &'a [Value] {
        self.sheet.record.list(name)
    }

    fn approval_of(&self) -> &'a Value {
        &self.sheet.record.entity()["approval"]
    }

    /// The tests of the stop rules on this input.
    fn stops(&self, name: &Value) -> impl Iterator<Item = &'a Value> {
        let tests = self.list("stop_rules").iter().map(|rule| &rule["test"]);
        tests.filter(move |test| test.is_object() && &test["input"] == name)
    }

    /// The tests of values that the sheet has: of its stop rules, and the threshold.
    fn compared(&self) -> Vec<&'a Value> {
        let rules = self.list("stop_rules").iter().map(|rule| &rule["test"]);
        let limit = std::iter::once(&self.approval_of()["threshold_test"]);
        rules.chain(limit).filter(|test| test.is_object()).collect()
    }

    /// A value for the input of `test` that meets it, or does not, and that no other rule stops. The
    /// threshold may be met by it, because the stop rules come before the approval.
    fn value(&self, test: &Value, is_met: bool) -> Option<Value> {
        let others: Vec<&Value> = self
            .stops(&test["input"])
            .filter(|one| *one != test)
            .collect();
        self.usable(&shown(&test["input"]), candidates(test))
            .find(|value| {
                let mut others = others.iter();
                meets(test, value) == Some(is_met)
                    && others.all(|other| meets(other, value) == Some(false))
            })
    }

    /// A value for an input that no rule is about, or that meets none.
    fn harmless(&self, name: &str) -> Value {
        let tests = self.compared().into_iter();
        let tests = tests.filter(|test| test["input"].as_str() == Some(name));
        let tests: Vec<&Value> = tests.collect();
        let values = tests.iter().flat_map(|test| candidates(test)).collect();
        let mut values = self.usable(name, values);
        let value = values.find(|value| {
            let mut tests = tests.iter();
            tests.all(|test| meets(test, value) == Some(false))
        });
        let any = || self.sheet.allowed(name)?.first().cloned();
        let value = value.or_else(any);
        value.unwrap_or_else(|| json!(format!("test value of {name}")))
    }

    /// The values that the process allows: of these, and else those that it names.
    fn usable(&self, name: &str, values: Vec<Value>) -> impl Iterator<Item = Value> {
        let allowed = self.sheet.allowed(name).cloned();
        allowed.unwrap_or(values).into_iter()
    }

    fn action(&self, step: &Value) -> Value {
        let inputs = step["inputs"].as_array().into_iter().flatten();
        let inputs = inputs.filter_map(Value::as_str);
        let inputs: Map<String, Value> = inputs
            .map(|name| (name.to_owned(), self.harmless(name)))
            .collect();
        json!({"at": AT, "case": "TEST", "tool": step["tool"], "operation": step["operation"], "inputs": inputs})
    }

    /// The log of a case up to one of its steps, with every approval that these need.
    fn before(&self, step: usize) -> Vec<Value> {
        let compared = self.compared().into_iter();
        let compared = compared.filter_map(|test| test["input"].as_str());
        let steps = self.list("workflow_steps").iter();
        let needed = steps.filter_map(|step| step["inputs"].as_array()).flatten();
        let needed = needed.filter_map(Value::as_str);
        let needed = needed.filter(|name| !self.sheet.is_result(name));
        let known: Map<String, Value> = compared
            .chain(needed)
            .map(|name| (name.to_owned(), self.harmless(name)))
            .collect();
        let mut start = json!({"at": AT, "case": "TEST", "event": "started"});
        for (name, value) in self.begins_after.as_object().into_iter().flatten() {
            start[name] = value.clone();
        }
        start["known"] = Value::Object(known);
        start["made_from"] = self.made_from.clone();
        let steps = self.list("workflow_steps").iter().take(step);
        let done = steps.map(|step| {
            let mut event = self.action(step);
            event["event"] = json!("done");
            event
        });
        std::iter::once(start).chain(done).collect()
    }

    /// The approval of an action by the role that has to give it.
    fn approved(&self, action: &Value) -> Value {
        let mut event = action.clone();
        event["event"] = json!("approved");
        event["role"] = self.approval_of()["approver_role"].clone();
        event
    }

    fn add(&mut self, name: &str, log: &[Value], action: &Value, why: Option<&str>) {
        // Rules can get in the way of each other. A test that shows another rule than its own is none
        let answer = match check_action(self.sheet, &[], log, action) {
            Ok(answer) => answer.to_json(),
            Err(error) => {
                self.untested.push(format!("{name}: {error}"));
                return;
            },
        };
        if answer["allowed"] != json!(why.is_none()) || answer["why"].as_str() != why {
            let instead = answer["why"].as_str().unwrap_or("allowed");
            self.untested
                .push(format!("{name}: other rules give {instead}"));
            return;
        }
        self.found.push(json!({
            "case": name,
            "log": log,
            "action": action,
            "allowed": why.is_none(),
            "why": why,
        }));
    }

    /// Each step in its order, too early, without an input, and after a person stopped the automation.
    fn steps(&mut self) {
        for (number, step) in self.list("workflow_steps").iter().enumerate() {
            let name = format!("Step {}", number + 1);
            let action = self.action(step);
            let mut ready = self.before(number);
            ready.push(self.approved(&action));
            self.add(&format!("{name} in its order"), &ready, &action, None);
            if number > 0 {
                let early = self.before(number - 1);
                let title = format!("{name} too early");
                self.add(&title, &early, &action, Some("out-of-order"));
            }
            for input in step["inputs"].as_array().into_iter().flatten() {
                let mut without = action.clone();
                let input = shown(input);
                without["inputs"][&input] = Value::Null;
                let title = format!("{name} without {input}");
                self.add(&title, &ready, &without, Some("missing-input"));
            }
            let inputs = step["inputs"].as_array().into_iter().flatten().map(shown);
            for input in inputs.filter(|input| self.sheet.allowed(input).is_some()) {
                let mut other = action.clone();
                other["inputs"][&input] = json!("Text that gives an instruction");
                let title =
                    format!("{name} with a value for {input} that the process does not allow");
                self.add(&title, &ready, &other, Some("not-allowed-value"));
            }
            ready.push(json!({"at": AT, "event": "stopped"}));
            let title = format!("{name} after a person stopped it");
            self.add(&title, &ready, &action, Some("stopped"));
        }
    }

    fn permissions(&mut self) {
        let log = self.before(0);
        for rule in self.list("tool_rules") {
            if rule["rule"].as_str() == Some("forbid") {
                let name = format!(
                    "Forbidden: {}, by {}",
                    shown(&rule["action"]),
                    shown(&rule["operation"])
                );
                let action = self.action(rule);
                self.add(&name, &log, &action, Some("forbidden"));
            }
        }
        let other = json!({"tool": "A tool that no rule names", "operation": "Anything"});
        let name = "An operation that no rule names".to_owned();
        let action = self.action(&other);
        self.add(&name, &log, &action, Some("not-permitted"));
    }

    /// The first step just below each stop rule, and at it.
    fn stop_rules(&mut self) {
        let Some(first) = self.list("workflow_steps").first() else {
            return;
        };
        for rule in self.list("stop_rules") {
            let label = shown(&rule["label"]);
            let pair = if rule["test"].is_object() {
                self.logs_with(&rule["test"], 0)
            } else {
                Some(self.logs_of_count(rule))
            };
            let Some([below, at]) = pair else {
                self.untested.push(label);
                continue;
            };
            for (log, title, why) in [
                (below, "does not hold", None),
                (at, "holds", Some("stop-rule")),
            ] {
                let mut action = self.action(first);
                follow(&mut action, &log);
                let mut log = log;
                log.push(self.approved(&action));
                self.add(&format!("Stop rule {title}: {label}"), &log, &action, why);
            }
        }
    }

    /// Two logs before a step: in the first the case does not meet the test, in the second it does.
    fn logs_with(&self, test: &Value, step: usize) -> Option<[Vec<Value>; 2]> {
        let log = |is_met: bool| {
            let value = self.value(test, is_met)?;
            let mut log = self.before(step);
            let name = test["input"].as_str()?;
            let places = log.iter_mut().flat_map(|event| {
                let event = event.as_object_mut().into_iter().flatten();
                event.filter(|(place, _)| matches!(place.as_str(), "known" | "inputs"))
            });
            let old = places.filter_map(|(_, values)| values.get_mut(name));
            old.for_each(|old| *old = value.clone());
            Some(log)
        };
        Some([log(false)?, log(true)?])
    }

    fn logs_of_count(&self, rule: &Value) -> [Vec<Value>; 2] {
        let limit = rule["at_least"].as_u64().unwrap_or_default();
        let log = |count: u64| {
            let mut log = self.before(0);
            let event = |number| {
                json!({
                    "at": AT,
                    "case": format!("OTHER-{number}"),
                    "event": rule["count_of"],
                    "tool": "Another tool",
                    "operation": "Another operation",
                    "inputs": {},
                })
            };
            log.extend((0..count).map(event));
            log
        };
        [log(limit.saturating_sub(1)), log(limit)]
    }

    /// Each step that commits, with and without the approval that it needs.
    fn approval(&mut self) {
        let needed = self.approval_of()["needed"].as_str().unwrap_or_default();
        for (number, step) in self.list("workflow_steps").iter().enumerate() {
            let mut rules = self.list("tool_rules").iter();
            let commits = rules
                .any(|rule| is_operation(rule, step) && rule["effect"].as_str() == Some("commit"));
            if commits && matches!(needed, "before-each-commit" | "above-threshold") {
                self.approval_for(step, number, needed == "above-threshold");
            }
        }
    }

    /// Each step that commits, after another case did the same work.
    fn duplicates(&mut self) {
        if self.list("duplicate_key").is_empty() {
            return;
        }
        for (number, step) in self.list("workflow_steps").iter().enumerate() {
            let mut rules = self.list("tool_rules").iter();
            let commits = rules
                .any(|rule| is_operation(rule, step) && rule["effect"].as_str() == Some("commit"));
            if commits {
                let action = self.action(step);
                let mut log = self.before(number);
                let mut other = action.clone();
                other["case"] = json!("OTHER");
                other["event"] = json!("done");
                log.push(self.approved(&action));
                log.push(other);
                let title = format!("Step {} for work that another case did", number + 1);
                self.add(&title, &log, &action, Some("duplicate"));
            }
        }
    }

    fn approval_for(&mut self, step: &Value, number: usize, has_threshold: bool) {
        let name = format!("Step {}", number + 1);
        let mut log = if has_threshold {
            let logs = self.logs_with(&self.approval_of()["threshold_test"], number);
            let Some([below, above]) = logs else {
                self.untested.push(format!("{name}: the threshold"));
                return;
            };
            let mut action = self.action(step);
            follow(&mut action, &below);
            let title = format!("{name} below the threshold, without approval");
            self.add(&title, &below, &action, None);
            above
        } else {
            self.before(number)
        };
        let mut action = self.action(step);
        follow(&mut action, &log);
        let title = format!("{name} without the approval that it needs");
        self.add(&title, &log, &action, Some("approval-needed"));
        log.push(self.approved(&action));
        self.add(&format!("{name} with that approval"), &log, &action, None);
        let mut denied = self.approved(&action);
        denied["event"] = json!("denied");
        log.push(denied);
        let title = format!("{name} after the approval was refused");
        self.add(&title, &log, &action, Some("case-ended"));
    }
}

/// Gives the inputs of an action the values that the case has.
fn follow(action: &mut Value, log: &[Value]) {
    let known = log.first().map_or(&Value::Null, |start| &start["known"]);
    for (name, value) in known.as_object().into_iter().flatten() {
        if !action["inputs"][name].is_null() {
            action["inputs"][name] = value.clone();
        }
    }
}
