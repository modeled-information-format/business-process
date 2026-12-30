//! Whether an automation may do one action now.

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use super::sheet::{Sheet, SheetError, is_operation};
use crate::outcomes::{meets, same, whole};
use crate::records::Record;
use crate::rules::{changes, commits, shown};

/// What an event in the log of an automation can be.
const EVENTS: [&str; 13] = [
    "started",
    "begun",
    "done",
    "failed",
    "timed-out",
    "refused",
    "asked",
    "approved",
    "denied",
    "stopped",
    "resumed",
    "handed-over",
    "finished",
];

/// What to do after a refusal.
#[derive(Debug, Clone, Copy)]
enum Then {
    /// Nothing but leave this action out.
    LeaveOut,
    /// Ask the role that approves.
    Ask,
    /// Give the case to a person.
    HandOver,
    /// Do nothing more in any case.
    Stop,
}

/// Whether an action is allowed, and if not, why.
#[derive(Debug)]
pub struct Verdict {
    refusal: Option<(&'static str, String, Then)>,
    made_from: String,
    fallback: String,
}

impl Verdict {
    /// Whether the action may be done.
    pub const fn is_allowed(&self) -> bool {
        self.refusal.is_none()
    }

    /// The verdict as JSON: `allowed`, the digest of the records in `made_from`, and for a refusal
    /// its reason in `why` and `says`, and what to do in `then`.
    pub fn to_json(&self) -> Value {
        let mut found = json!({"allowed": self.is_allowed()});
        if let Some((why, says, then)) = &self.refusal {
            found["why"] = json!(why);
            found["says"] = json!(says);
            found["then"] = json!(match then {
                Then::LeaveOut => "leave-out",
                Then::Ask => "ask",
                Then::HandOver => "hand-over",
                Then::Stop => "stop",
            });
            if matches!(then, Then::HandOver | Then::Stop) {
                found["fallback"] = json!(self.fallback);
            }
        }
        found["made_from"] = json!(self.made_from);
        found
    }
}

type Refusal = (&'static str, String, Then);

/// Says whether the automation may do `action` after what `log` holds, the oldest event first.
/// With `problems` in the records, which `check_records` finds, nothing is allowed.
///
/// # Errors
///
/// Fails if the action or an event cannot be read. The action is not allowed then.
pub fn check_action(
    sheet: &Sheet<'_>,
    problems: &[String],
    log: &[Value],
    action: &Value,
) -> Result<Verdict, SheetError> {
    usable_log(log)?;
    let now = usable(action, "the action")?;
    let missing = ["case", "tool", "operation"].into_iter();
    let missing = missing.filter(|name| action[*name].as_str().is_none_or(str::is_empty));
    if let Some(name) = missing.into_iter().next() {
        return Err(SheetError::Unusable {
            place: "the action".to_owned(),
            reason: format!("has no {name}"),
        });
    }
    let made_from = sheet.made_from();
    let check = Check {
        sheet,
        log,
        action,
        now,
        made_from: &made_from,
    };
    // Last, so that a refusal names the reason that is nearest to the action
    let faulty = || {
        let problem = problems.first()?;
        let says = format!("the check finds a problem in the records: {problem}");
        Some(("faulty-records", says, Then::Stop))
    };
    Ok(Verdict {
        refusal: check.all().err().or_else(faulty),
        made_from,
        fallback: sheet.record.text("fallback").to_owned(),
    })
}

/// Fails if an event of the log cannot be read.
pub(super) fn usable_log(log: &[Value]) -> Result<(), SheetError> {
    for (number, event) in log.iter().enumerate() {
        let place = format!("line {} of the log", number + 1);
        usable(event, &place)?;
        if !EVENTS.contains(&event["event"].as_str().unwrap_or_default()) {
            let reason = format!("{} is no event", shown(&event["event"]));
            return Err(SheetError::Unusable { place, reason });
        }
        let acts = [
            "begun",
            "done",
            "failed",
            "timed-out",
            "asked",
            "approved",
            "denied",
        ];
        if is(event, &acts) {
            let missing = ["tool", "operation"].into_iter();
            let mut missing =
                missing.filter(|name| event[*name].as_str().is_none_or(str::is_empty));
            let missing = missing
                .next()
                .or_else(|| event["inputs"].is_null().then_some("inputs"));
            if let Some(name) = missing {
                let reason = format!("has no {name}");
                return Err(SheetError::Unusable { place, reason });
            }
        }
        let is_of_all = is(event, &["stopped", "resumed"]) && event["case"].is_null();
        if !is_of_all && event["case"].as_str().is_none_or(str::is_empty) {
            let reason = "has no case".to_owned();
            return Err(SheetError::Unusable { place, reason });
        }
    }
    Ok(())
}

/// Why an event of the log was not allowed when it happened, after what the log has before it.
pub(super) fn departure(
    sheet: &Sheet<'_>,
    made_from: &str,
    before: &[Value],
    event: &Value,
) -> Result<Option<&'static str>, SheetError> {
    let now = usable(event, "an event")?;
    let check = Check {
        sheet,
        log: before,
        action: event,
        now,
        made_from,
    };
    Ok(check.all().err().map(|(why, ..)| why))
}

/// The actions that began, and whose end the log does not have.
pub(super) fn without_end(log: &[Value]) -> impl Iterator<Item = (usize, &Value)> {
    let begun = log
        .iter()
        .enumerate()
        .filter(|(_, one)| is(one, &["begun"]));
    begun.filter(|(number, begun)| {
        let mut later = log.iter().skip(number + 1);
        !later.any(|one| {
            is(one, &["done", "failed", "timed-out"])
                && one["case"] == begun["case"]
                && is_operation(one, begun)
        })
    })
}

/// What is not known about a change that a case began. Without the control sheet, each operation may
/// be a change.
pub(super) fn half_finished(
    sheet: Option<&Sheet<'_>>,
    log: &[Value],
    case: &str,
) -> Option<String> {
    let is_change = |one: &&Value| {
        sheet.is_none_or(|sheet| {
            let mut rules = sheet.record.list("tool_rules").iter();
            rules.any(|rule| is_operation(rule, one) && changes(rule))
        })
    };
    let is_of_case = |one: &&Value| one["case"].as_str() == Some(case);
    // Only a reading is repeated. So without the sheet, what was done later was one
    let is_done = |after: usize, one: &Value| {
        let mut later = log.iter().skip(after).filter(is_of_case);
        sheet.is_none() && later.any(|two| is(two, &["done"]) && is_operation(two, one))
    };
    let mut late = log.iter().enumerate();
    let late = late.find(|(number, one)| {
        is(one, &["timed-out"]) && is_of_case(one) && is_change(one) && !is_done(*number, one)
    });
    let late = late.map(|(_, one)| (one, "gave no answer, so nobody knows whether it was done"));
    let mut open = without_end(log).map(|(_, one)| one);
    let mut open = || open.find(|one| is_of_case(one) && is_change(one));
    let without =
        "has no end in the log: it may still be at work, or nobody knows whether it was done";
    let (one, says) = late.or_else(|| open().map(|one| (one, without)))?;
    Some(format!("{} began and {says}", title(one)))
}

/// The stop rule that holds for what a case came to, and whether it hands the case over instead of
/// stopping everything.
pub(super) fn held_rule(sheet: &Sheet<'_>, log: &[Value], case: &str) -> Option<(String, bool)> {
    let action = json!({"case": case, "inputs": {}});
    let check = Check {
        sheet,
        log,
        action: &action,
        now: log.iter().filter_map(time).max()?,
        made_from: "",
    };
    let (_, says, then) = check.stop_rules(Effect::Nothing).err()?;
    Some((says, matches!(then, Then::HandOver)))
}

/// The next step of a case, unless all are done.
pub(super) fn open_step<'a>(sheet: &Sheet<'a>, log: &[Value], case: &str) -> Option<&'a Value> {
    let mut next = sheet.record.list("workflow_steps").iter().peekable();
    let of_case = log.iter().filter(|one| one["case"].as_str() == Some(case));
    for done in of_case.filter(|one| is(one, &["done"])) {
        next.next_if(|step| is_operation(step, done));
    }
    next.next()
}

/// The time of an action or event, if its parts have the right form.
fn usable(one: &Value, place: &str) -> Result<Timestamp, SheetError> {
    let wrong = |reason: &str| SheetError::Unusable {
        place: place.to_owned(),
        reason: reason.to_owned(),
    };
    for name in ["inputs", "outputs", "known"] {
        if !one[name].is_null() && !one[name].is_object() {
            return Err(wrong(&format!("its {name} are no object")));
        }
    }
    let at = one["at"].as_str().and_then(|at| at.parse().ok());
    at.ok_or_else(|| wrong("has no time in `at`, such as 2026-12-30T09:00:00Z"))
}

/// The parts of an object, or none.
fn parts(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flatten()
}

pub(super) fn is_empty(value: &Value) -> bool {
    value.is_null() || value.as_str().is_some_and(|text| text.trim().is_empty())
}

/// What the events of a case tell about it.
pub(super) fn known<'a>(
    sheet: &Sheet<'_>,
    events: impl Iterator<Item = &'a Value>,
) -> Map<String, Value> {
    let mut known = Map::new();
    for event in events {
        let used = parts(&event["inputs"]).filter(|(name, value)| {
            is(event, &["done"]) && !is_empty(value) && sheet.is_result(name)
        });
        known.extend(used.map(|(name, value)| (name.clone(), value.clone())));
        let given = match event["event"].as_str() {
            Some("started") => &event["known"],
            Some("done") => &event["outputs"],
            _ => &Value::Null,
        };
        for (name, value) in parts(given) {
            // An empty value says that nobody knows it now
            known.remove(name);
            if !is_empty(value) {
                known.insert(name.clone(), value.clone());
            }
        }
    }
    known
}

/// The name of an operation for a person.
pub(super) fn title(one: &Value) -> String {
    format!("{} in {}", shown(&one["operation"]), shown(&one["tool"]))
}

struct Check<'a> {
    sheet: &'a Sheet<'a>,
    log: &'a [Value],
    action: &'a Value,
    now: Timestamp,
    made_from: &'a str,
}

/// What an operation does to the things that it is used on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    Nothing,
    Draft,
    Commit,
}

impl<'a> Check<'a> {
    /// The first reason against the action.
    fn all(&self) -> Result<(), Refusal> {
        self.approved_sheet()?;
        let effect = self.permission()?;
        self.not_stopped()?;
        self.case()?;
        self.not_half_finished()?;
        self.order(effect)?;
        self.values()?;
        self.stop_rules(effect)?;
        if effect == Effect::Commit {
            self.not_twice()?;
            self.approval()?;
        }
        Ok(())
    }

    fn rules(&self, name: &str) -> &'a [Value] {
        self.sheet.record.list(name)
    }

    /// The events of this case, the oldest first.
    fn of_case(&self) -> impl Iterator<Item = &'a Value> {
        let case = &self.action["case"];
        self.log.iter().filter(move |one| &one["case"] == case)
    }

    /// The events of the kind with the same operation as the action.
    fn same<'b>(
        &self,
        events: impl Iterator<Item = &'b Value>,
        kinds: &'static [&'static str],
    ) -> impl Iterator<Item = &'b Value> {
        events.filter(move |one| is(one, kinds) && is_operation(one, self.action))
    }

    fn approved_sheet(&self) -> Result<(), Refusal> {
        let id = self.sheet.record.name();
        if let Some(reason) = self.sheet.not_ready() {
            let says = format!("{id} may do nothing: {reason}");
            return Err(("not-approved", says, Then::Stop));
        }
        if self.sheet.current_version().is_none() {
            let from = shown(&self.sheet.record.entity()["source_definition_version"]);
            let says =
                format!("{id} was made from version {from}, and that is not the version now");
            return Err(("out-of-date", says, Then::Stop));
        }
        Ok(())
    }

    /// What the operation changes, if a rule permits it and none forbids it.
    fn permission(&self) -> Result<Effect, Refusal> {
        let mine = self.rules("tool_rules").iter();
        let mine: Vec<&Value> = mine.filter(|one| is_operation(one, self.action)).collect();
        let find = |rule: &str| mine.iter().find(|one| one["rule"].as_str() == Some(rule));
        let what = title(self.action);
        if let Some(rule) = find("forbid") {
            let says = format!("{what} is forbidden: {}", shown(&rule["action"]));
            return Err(("forbidden", says, Then::LeaveOut));
        }
        if find("permit").is_none() {
            let says = format!("no rule permits {what}");
            return Err(("not-permitted", says, Then::LeaveOut));
        }
        // Of several rules the strictest holds
        Ok(if mine.iter().any(|one| commits(one)) {
            Effect::Commit
        } else if mine.iter().any(|one| changes(one)) {
            Effect::Draft
        } else {
            Effect::Nothing
        })
    }

    fn not_stopped(&self) -> Result<(), Refusal> {
        // Only the whole automation can end a stop of the whole, and only the case one of the case
        let is_stopped = |case: &Value| {
            let turns = self.log.iter().rev().filter(|one| &one["case"] == case);
            let mut turns = turns.filter(|one| is(one, &["stopped", "resumed"]));
            turns.next().is_some_and(|one| is(one, &["stopped"]))
        };
        if is_stopped(&Value::Null) || is_stopped(&self.action["case"]) {
            let says = "the automation is stopped".to_owned();
            return Err(("stopped", says, Then::Stop));
        }
        Ok(())
    }

    /// Whether the case is open, and began at the right place with these records.
    fn case(&self) -> Result<(), Refusal> {
        let case = shown(&self.action["case"]);
        let ends = ["handed-over", "finished", "denied"];
        if let Some(end) = self.of_case().find(|one| is(one, &ends)) {
            let says = format!("case {case} is over: {}", shown(&end["event"]));
            return Err(("case-ended", says, Then::HandOver));
        }
        let Some(start) = self.of_case().find(|one| is(one, &["started"])) else {
            let says = format!("case {case} was not started");
            return Err(("not-started", says, Then::LeaveOut));
        };
        if start["made_from"].as_str() != Some(self.made_from) {
            let says = format!(
                "the records changed after case {case} began, or it does not say from which it was made"
            );
            return Err(("out-of-date", says, Then::HandOver));
        }
        if !self.leads_here(start) {
            let says = format!(
                "case {case} came from {}, which does not lead to this work",
                shown(&start["after"])
            );
            return Err(("wrong-start", says, Then::HandOver));
        }
        Ok(())
    }

    /// Whether the process goes on from where the case came to the work of this automation.
    fn leads_here(&self, start: &Value) -> bool {
        let records = self.sheet.records;
        let Some(from) = start["after"].as_str().and_then(|id| records.by_id(id)) else {
            return false;
        };
        let work = records.targets(self.sheet.record, "automates");
        let is_work = |one: &Record| work.iter().any(|work| work.path == one.path);
        let next = records.targets(from, "followed-by");
        let mut next = next.into_iter().filter(|one| is_work(one));
        if from.text("direction") != "split" {
            return next.next().is_some();
        }
        let label = &start["outcome"];
        let chosen = from.list("outcomes").iter();
        let chosen = chosen.filter(|one| !label.is_null() && &one["label"] == label);
        let chosen: Vec<&str> = chosen.filter_map(|one| one["target_id"].as_str()).collect();
        next.any(|next| chosen.contains(&next.name()))
    }

    fn not_half_finished(&self) -> Result<(), Refusal> {
        let case = self.action["case"].as_str().unwrap_or_default();
        half_finished(Some(self.sheet), self.log, case)
            .map_or(Ok(()), |says| Err(("half-finished", says, Then::HandOver)))
    }

    /// A step only if it is the next one. What is no step may change nothing.
    fn order(&self, effect: Effect) -> Result<(), Refusal> {
        let steps = self.rules("workflow_steps");
        if !steps.iter().any(|step| is_operation(step, self.action)) {
            if effect == Effect::Nothing {
                return Ok(());
            }
            let says = format!("{} is no step of the workflow", title(self.action));
            return Err(("out-of-order", says, Then::LeaveOut));
        }
        let case = self.action["case"].as_str().unwrap_or_default();
        let Some(next) = open_step(self.sheet, self.log, case) else {
            let says = "every step of this case is done".to_owned();
            return Err(("out-of-order", says, Then::LeaveOut));
        };
        if !is_operation(next, self.action) {
            let says = format!("the next step is {}", title(next));
            return Err(("out-of-order", says, Then::LeaveOut));
        }
        let needed = next["inputs"].as_array().into_iter().flatten();
        let mut missing = needed.filter_map(Value::as_str);
        let missing = missing.find(|name| is_empty(&self.action["inputs"][*name]));
        missing.map_or(Ok(()), |name| Err(missing_input(name)))
    }

    /// What is known about the case: what it began with, what its steps gave, and each result of the
    /// work that a step used. The last one counts.
    fn known(&self) -> Map<String, Value> {
        known(self.sheet, self.of_case())
    }

    /// A value that the case has cannot become another one on the way, and a result of the work is one
    /// that the process allows.
    fn values(&self) -> Result<(), Refusal> {
        let known = self.known();
        for (name, value) in parts(&self.action["inputs"]) {
            let allowed = self.sheet.allowed(name);
            if allowed.is_some_and(|allowed| !allowed.iter().any(|one| same(one, value))) {
                let says = format!("the process does not allow this value for {name}");
                return Err(("not-allowed-value", says, Then::HandOver));
            }
        }
        let inputs = parts(&self.action["inputs"]);
        // Nobody can know a result of the work before
        let is_new = |name: &str| !known.contains_key(name) && self.sheet.is_result(name);
        for (name, value) in inputs.filter(|(name, value)| !is_empty(value) && !is_new(name)) {
            let Some(has) = known.get(name) else {
                let says = format!("nothing in this case gave the {name}, so it may be invented");
                return Err(("unknown-input", says, Then::HandOver));
            };
            if !same(has, value) {
                let says = format!(
                    "the {name} of this case is {}, not {}",
                    shown(has),
                    shown(value)
                );
                return Err(("other-value", says, Then::LeaveOut));
            }
        }
        Ok(())
    }

    /// A value of the action, or else of the case.
    fn value(&self, name: &str) -> Option<Value> {
        let own = &self.action["inputs"][name];
        let value = if is_empty(own) {
            self.known().remove(name)?
        } else {
            own.clone()
        };
        (!is_empty(&value)).then_some(value)
    }

    fn stop_rules(&self, effect: Effect) -> Result<(), Refusal> {
        for rule in self.rules("stop_rules") {
            let label = shown(&rule["label"]);
            let hands_over = rule["then"].as_str() == Some("hand-over");
            let then = [Then::Stop, Then::HandOver][usize::from(hands_over)];
            let holds = self.holds(rule);
            // A step that reads may still find the value out
            if holds.is_none() && effect != Effect::Nothing {
                let name = shown(&rule["test"]["input"]);
                let says = format!("nobody knows {name}, so a stop rule cannot be tested: {label}");
                return Err(("stop-rule", says, Then::HandOver));
            }
            if holds == Some(true) {
                let says = format!("a stop rule holds: {label}");
                return Err(("stop-rule", says, then));
            }
            if !hands_over && self.held_before(rule) {
                let says =
                    format!("a stop rule held, and nobody started the automation again: {label}");
                return Err(("stop-rule", says, then));
            }
        }
        Ok(())
    }

    /// Whether a stop rule holds for this action. Nothing if the value for its test is not known.
    fn holds(&self, rule: &Value) -> Option<bool> {
        let test = &rule["test"];
        if test.is_object() {
            let value = self.value(test["input"].as_str().unwrap_or_default())?;
            // What cannot be compared counts as met
            return Some(meets(test, &value).unwrap_or(true));
        }
        let limit = rule["at_least"].as_u64().unwrap_or_default();
        let counted = self
            .counted(rule)
            .filter(|at| is_within(rule, *at, self.now));
        Some(counted.fold(0, |count, _| count + 1) >= limit)
    }

    /// The events since a person last started the whole automation again.
    fn since_restart(&self) -> impl Iterator<Item = &'a Value> {
        let restarts = |one: &Value| is(one, &["resumed"]) && one["case"].is_null();
        let from = self.log.iter().rposition(restarts).unwrap_or_default();
        self.log.iter().skip(from)
    }

    /// Whether a rule that stops everything held at some time in the log, in any case.
    fn held_before(&self, rule: &Value) -> bool {
        let test = &rule["test"];
        if test.is_object() {
            let name = test["input"].as_str().unwrap_or_default();
            // What was refused for another reason may have had an invented value
            let is_true = |one: &&Value| {
                !is(one, &["refused"]) || matches!(one["why"].as_str(), None | Some("stop-rule"))
            };
            let values = self
                .since_restart()
                .filter(is_true)
                .flat_map(|one| ["known", "inputs", "outputs"].map(|place| &one[place][name]));
            let mut values = values.filter(|value| !is_empty(value));
            return values.any(|value| meets(test, value).unwrap_or(true));
        }
        let limit = rule["at_least"].as_u64().unwrap_or_default();
        let limit = usize::try_from(limit).unwrap_or(usize::MAX).max(1);
        let mut times: Vec<Timestamp> = self.counted(rule).collect();
        times.sort_unstable();
        times.windows(limit).any(|some| {
            let ends = some.first().zip(some.last());
            ends.is_some_and(|(first, last)| is_within(rule, *first, *last))
        })
    }

    /// When it happened that the rule counts, since a person last started the automation again.
    fn counted(&self, rule: &'a Value) -> impl Iterator<Item = Timestamp> {
        let events = self.since_restart();
        let events = events.filter(move |one| one["event"] == rule["count_of"]);
        events.filter_map(time)
    }

    /// Whether the same work was done before, in any case.
    fn not_twice(&self) -> Result<(), Refusal> {
        let names = self.rules("duplicate_key").iter();
        let names: Vec<&str> = names.filter_map(Value::as_str).collect();
        if names.is_empty() {
            return Ok(());
        }
        let own = &self.action["inputs"];
        if let Some(name) = names.iter().find(|name| is_empty(&own[**name])) {
            return Err(missing_input(name));
        }
        // One tool may give a number, and another the same number as a text
        let has = |one: &Value| {
            names.iter().all(|name| {
                let (own, other) = (&own[*name], &one["inputs"][*name]);
                let text = |one: &Value| whole(one).unwrap_or_else(|| shown(one).trim().to_owned());
                same(own, other) || text(own) == text(other)
            })
        };
        let open = without_end(self.log).map(|(_, one)| one);
        let open = open.filter(|one| is_operation(one, self.action));
        let mut before = self
            .same(self.log.iter(), &["done", "timed-out"])
            .chain(open);
        if let Some(before) = before.find(|one| has(one)) {
            let says = format!(
                "{} was done for the same {} in case {}",
                title(self.action),
                names.join(" and "),
                shown(&before["case"])
            );
            return Err(("duplicate", says, Then::HandOver));
        }
        Ok(())
    }

    fn approval(&self) -> Result<(), Refusal> {
        let approval = &self.sheet.record.entity()["approval"];
        let is_needed = match approval["needed"].as_str() {
            Some("none" | "sampled-after") => false,
            Some("above-threshold") => {
                let test = &approval["threshold_test"];
                let value = self.value(test["input"].as_str().unwrap_or_default());
                value.and_then(|value| meets(test, &value)).unwrap_or(true)
            },
            _ => true,
        };
        let role = &approval["approver_role"];
        let is_this = |one: &&Value| same(&one["inputs"], &self.action["inputs"]);
        let given = self.same(self.of_case(), &["approved"]);
        let given = given.filter(|one| !role.is_null() && &one["role"] == role);
        let used = self.same(self.of_case(), &["done", "timed-out"]);
        // One approval is for one action
        if !is_needed || given.filter(is_this).count() > used.filter(is_this).count() {
            return Ok(());
        }
        let says = format!(
            "{} needs the approval of {} for exactly these inputs",
            title(self.action),
            shown(role)
        );
        Err(("approval-needed", says, Then::Ask))
    }
}

/// Whether the first time is not longer before the last one than the rule says.
fn is_within(rule: &Value, first: Timestamp, last: Timestamp) -> bool {
    let minutes = rule["within_minutes"].as_i64();
    let limit = minutes.map(|minutes| i128::from(minutes) * 60_000_000_000);
    limit.is_none_or(|limit| last.duration_since(first).as_nanos() <= limit)
}

fn time(event: &Value) -> Option<Timestamp> {
    event["at"].as_str()?.parse().ok()
}

fn missing_input(name: &str) -> Refusal {
    let says = format!("the {name} is missing");
    ("missing-input", says, Then::HandOver)
}

pub(super) fn is(event: &Value, kinds: &[&str]) -> bool {
    event["event"]
        .as_str()
        .is_some_and(|event| kinds.contains(&event))
}
