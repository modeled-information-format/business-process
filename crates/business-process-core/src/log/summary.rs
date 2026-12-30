//! The counts of a log, held against the records of a process.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use super::case::Case;
use super::outcome::{Decision, Meaning};
use super::skips::Skips;
use super::{Event, EventLog, LogError, count};
use crate::Records;
use crate::records::Record;
use crate::runs::version_now;

/// What to count in a log besides the cases and the events.
#[derive(Debug, Default)]
pub struct Question {
    /// The `entity_id` of the process. It can be left out where the records hold one process.
    pub process: Option<String>,
    /// The decisions to count: the `entity_id` of a split, and the name of the attribute that
    /// holds its outcome in the log.
    pub decisions: Vec<(String, String)>,
    /// Pairs of activities: the cases that have the first and not the second are listed.
    pub without: Vec<(String, String)>,
    /// The version of the process that the runs followed, if a person states it.
    pub version: Option<String>,
}

/// How often a decision came up, and what was decided.
#[derive(Debug)]
pub(super) struct Decided {
    pub(super) id: String,
    /// Each outcome of the split, and how often it was taken.
    pub(super) outcomes: Vec<(String, usize)>,
    /// How often the value does not say what was decided.
    pub(super) unclear: usize,
}

impl Decided {
    /// How often the decision came up.
    pub(super) fn count(&self) -> usize {
        let taken: usize = self.outcomes.iter().map(|outcome| outcome.1).sum();
        taken + self.unclear
    }
}

/// The cases that have one activity and lack another.
#[derive(Debug)]
pub(super) struct Lack {
    pub(super) activity: String,
    pub(super) missing: String,
    pub(super) cases: Vec<String>,
    /// How many cases have the first activity.
    pub(super) of: usize,
}

/// The process that a log shows.
#[derive(Debug)]
pub(super) struct Process {
    pub(super) urn: String,
    pub(super) name: String,
    pub(super) ontology: Value,
}

/// What a log shows about one process, as numbers.
#[derive(Debug)]
pub struct Summary {
    pub(super) process: Process,
    pub(super) format: &'static str,
    pub(super) digest: String,
    pub(super) settings: String,
    pub(super) cases: usize,
    pub(super) started: Option<Timestamp>,
    pub(super) ended: Option<Timestamp>,
    /// How many events have each name.
    pub(super) names: Vec<(String, usize)>,
    /// How often each activity ran, by its `entity_id`.
    pub(super) activities: Vec<(String, usize)>,
    pub(super) decisions: Vec<Decided>,
    pub(super) skips: Vec<Skips>,
    pub(super) version: Option<String>,
    /// Every `entity_id` that the records have.
    pub(super) used_ids: BTreeSet<String>,
    pub(super) unmatched: Vec<String>,
    pub(super) lacks: Vec<Lack>,
    pub(super) notes: Vec<String>,
}

impl Summary {
    /// Counts the log against the records of a process.
    ///
    /// Events that belong to no case are left out, and so are steps on the way, such as the start
    /// of an activity. An event of several cases counts once. [`Summary::notes`] names all of these.
    ///
    /// # Errors
    ///
    /// Fails if the question names a process, decision or activity that is not there.
    pub fn count(log: &EventLog, records: &Records, question: &Question) -> Result<Self, LogError> {
        let process = process(records, question.process.as_deref())?;
        // An element that the process names twice is still one
        let mut parts = records.targets(process, "has-element");
        let mut seen = BTreeSet::new();
        parts.retain(|p| seen.insert(p.path.as_str()));
        let steps = parts.iter().copied();
        let steps: Vec<&Record> = steps.filter(|p| p.kind() == "process-activity").collect();
        let known: BTreeSet<&str> = steps.iter().flat_map(|step| step.log_names()).collect();
        let mut notes = log.notes.clone();
        let in_case: Vec<&Event> = log.events.iter().filter(|e| !e.cases.is_empty()).collect();
        let counted: Vec<&Event> = in_case.iter().copied().filter(|e| e.complete).collect();
        notes.extend(left_out(log, &in_case, &counted));

        let older = older_version(process, question.version.as_deref())?;
        notes.extend(older.map(|version| {
            format!("the runs followed version {version}, but were counted against a newer one")
        }));

        let names = tally(&counted);
        let activities = by_activity(&steps, &names, &mut notes);
        let mut decisions = Vec::new();
        for (place, (id, attribute)) in question.decisions.iter().enumerate() {
            if question.decisions.iter().take(place).any(|d| d.0 == *id) {
                return Err(LogError::Decision {
                    id: id.clone(),
                    reason: "it is named twice",
                });
            }
            let decision = Decision::find(records, process, &parts, id)?;
            decisions.push(decided(&decision, attribute, &counted, &mut notes));
        }
        let names_of = |name: &str| -> BTreeSet<String> {
            let own = steps.iter().filter(|step| step.text("name") == name);
            let own: Vec<&&Record> = own.collect();
            let listed = own.iter().flat_map(|step| step.log_names());
            let itself = own.is_empty().then_some(name);
            listed.chain(itself).map(str::to_owned).collect()
        };
        let is_known = |name: &str| {
            known.contains(name)
                || steps.iter().any(|step| step.text("name") == name)
                || log.events.iter().any(|e| e.activity == name)
        };
        let mut lacks = Vec::new();
        for (activity, missing) in &question.without {
            if let Some(name) = [activity, missing].into_iter().find(|n| !is_known(n)) {
                return Err(LogError::Activity { name: name.clone() });
            }
            let names = [activity, missing].map(|name| names_of(name));
            lacks.push(lack(activity, missing, &names, &counted));
        }
        let times = || in_case.iter().filter_map(|e| Some(e.time?.moment));
        let cases: BTreeSet<&String> = in_case.iter().flat_map(|e| &e.cases).collect();
        let unmatched = tally(&in_case).into_iter().map(|a| a.0);
        Ok(Self {
            process: Process {
                urn: process.urn.clone(),
                name: process.text("name").to_owned(),
                ontology: process.ontology().clone(),
            },
            format: log.format,
            digest: log.digest.clone(),
            settings: settings(log, question),
            cases: cases.len(),
            started: times().min(),
            ended: times().max(),
            unmatched: unmatched
                .filter(|name| !known.contains(name.as_str()))
                .collect(),
            names,
            activities,
            version: question.version.clone(),
            used_ids: records.iter().map(|r| r.id().to_owned()).collect(),
            decisions,
            skips: Skips::count(records, process, &parts, &log.events, older.is_some()),
            lacks,
            notes,
        })
    }

    /// What was left out of the counts or looks wrong in the log, one sentence each.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// The numbers as JSON. An outcome has two of them: how often it was taken, and how often the
    /// decision came up. The second one includes the times that are not clear.
    pub fn to_json(&self) -> Value {
        let counts = |all: &[(String, usize)]| -> Map<String, Value> {
            let all = all.iter();
            all.map(|(name, number)| (name.clone(), json!(number)))
                .collect()
        };
        let outcomes = |decided: &Decided| -> Map<String, Value> {
            let all = decided.outcomes.iter();
            all.map(|(label, taken)| (label.clone(), json!([taken, decided.count()])))
                .collect()
        };
        let decisions: Map<String, Value> = (self.decisions.iter())
            .map(|decided| (decided.id.clone(), Value::Object(outcomes(decided))))
            .collect();
        let unclear: Map<String, Value> = (self.decisions.iter())
            .map(|decided| (decided.id.clone(), json!(decided.unclear)))
            .collect();
        let skipped: Map<String, Value> = (self.skips.iter())
            .map(|skips| (skips.id.clone(), skips.counts().collect()))
            .collect();
        let lack = |l: &Lack| json!({"activity": l.activity, "missing": l.missing, "cases": l.cases, "of": l.of});
        json!({
            "cases": self.cases,
            "started": self.started.map(|t| t.to_string()),
            "ended": self.ended.map(|t| t.to_string()),
            "events_by_activity": counts(&self.names),
            "activity_counts": counts(&self.activities),
            "decision_counts": decisions,
            "unclear_counts": unclear,
            "skipped_counts": skipped,
            "unmatched_activities": self.unmatched,
            "without": self.lacks.iter().map(lack).collect::<Vec<_>>(),
            "log_digest": format!("sha256:{}", self.digest),
            "notes": self.notes,
        })
    }
}

/// The process with this `entity_id`, or the only one.
pub(crate) fn process<'a>(records: &'a Records, id: Option<&str>) -> Result<&'a Record, LogError> {
    let all: Vec<&Record> = (records.iter())
        .filter(|r| r.kind() == "process-definition")
        .collect();
    let mut named = all.iter().filter(|r| id.is_none_or(|id| r.id() == id));
    match (named.next(), named.next()) {
        (Some(process), None) => Ok(process),
        _ => Err(LogError::Process {
            known: if all.is_empty() {
                "no process definition".to_owned()
            } else {
                let ids: Vec<&str> = all.iter().map(|r| r.name()).collect();
                ids.join(", ")
            },
        }),
    }
}

/// What the counts leave out, or count in a way that a reader has to know.
fn left_out(log: &EventLog, in_case: &[&Event], counted: &[&Event]) -> Vec<String> {
    let notes = [
        (log.events.len() - in_case.len(), "of no case, left out"),
        (
            in_case.len() - counted.len(),
            "of a step on the way, such as a start, left out of the counts",
        ),
        (
            in_case.iter().filter(|e| e.time.is_none()).count(),
            "without a time that can be read, so not seen in started and ended",
        ),
        (
            (in_case.iter())
                .filter(|e| e.time.is_some_and(|time| !time.has_zone))
                .count(),
            "with a time without its zone, read as UTC",
        ),
        (
            counted.iter().filter(|e| e.cases.len() > 1).count(),
            "of several cases, counted once",
        ),
    ];
    let shown = notes.into_iter().filter(|(number, _)| *number > 0);
    shown
        .map(|(number, how)| format!("{} {how}", count(number, "event")))
        .collect()
}

/// How often each activity happened, in the order in which the log first names them.
fn tally(events: &[&Event]) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut places = BTreeMap::new();
    for event in events {
        let place = *places.entry(&event.activity).or_insert(found.len());
        if let Some(activity) = found.get_mut(place) {
            activity.1 += 1;
        } else {
            found.push((event.activity.clone(), 1));
        }
    }
    found
}

/// What a person calls a step: its `entity_id`, or else its name, or else its address.
fn called(step: &Record) -> &str {
    let name = step.text("name");
    if step.id().is_empty() && !name.is_empty() {
        name
    } else {
        step.name()
    }
}

/// How often each activity ran, in the order of the process. Activities that share a name are left
/// out, because its events do not say which one they show.
fn by_activity(
    steps: &[&Record],
    names: &[(String, usize)],
    notes: &mut Vec<String>,
) -> Vec<(String, usize)> {
    let mut owners: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for step in steps {
        for name in step.log_names() {
            owners.entry(name).or_default().push(called(step));
        }
    }
    owners.retain(|_, ids| ids.len() > 1);
    for (name, ids) in &owners {
        let ids = ids.join(", ");
        notes.push(format!(
            "the name '{name}' belongs to several activities, so these are not counted: {ids}"
        ));
    }
    let unnamed = steps.iter().filter(|step| step.id().is_empty());
    let unnamed: Vec<&str> = unnamed.map(|step| called(step)).collect();
    if !unnamed.is_empty() {
        let unnamed = unnamed.join(", ");
        notes.push(format!(
            "activities without an entity_id, which are not counted: {unnamed}"
        ));
    }
    let is_clear = |step: &&&Record| {
        let mut names = step.log_names().into_iter();
        !step.id().is_empty() && !names.any(|name| owners.contains_key(name))
    };
    let ran = |step: &&Record| {
        let own = step.log_names();
        let of_step = names
            .iter()
            .filter(|(name, _)| own.contains(&name.as_str()));
        (
            step.id().to_owned(),
            of_step.map(|(_, number)| number).sum(),
        )
    };
    steps.iter().filter(is_clear).map(ran).collect()
}

/// The version of the process that the runs followed, if the records have a newer one.
fn older_version<'a>(
    process: &Record,
    version: Option<&'a str>,
) -> Result<Option<&'a str>, LogError> {
    let Some(version) = version else {
        return Ok(None);
    };
    let is_now = version_now(process, version).ok_or_else(|| LogError::Version {
        version: version.to_owned(),
    })?;
    Ok((!is_now).then_some(version))
}

/// How often a decision came up, and how often each outcome was taken.
fn decided(
    decision: &Decision<'_>,
    attribute: &str,
    events: &[&Event],
    notes: &mut Vec<String>,
) -> Decided {
    let id = decision.split.id();
    let mut taken: BTreeMap<&str, usize> = BTreeMap::new();
    let mut unclear = 0;
    let (mut not_allowed, mut rest) = (Vec::new(), Vec::new());
    let mut rest_cases: BTreeSet<&str> = BTreeSet::new();
    let of_decision = || events.iter().filter(|event| decision.is_shown_by(event));
    let absent = of_decision().filter(|event| values(event, attribute).is_empty());
    let absent = absent.count();
    let standing = standing(decision, attribute, events);
    for (event, cases) in &standing.events {
        let values = values(event, attribute);
        match meaning(decision, event, &values) {
            Meaning::Outcome(label) => *taken.entry(label).or_default() += 1,
            Meaning::Rest(label) => {
                *taken.entry(label).or_default() += 1;
                rest.extend(values);
                rest_cases.extend(cases);
            },
            Meaning::NotAllowed => not_allowed.extend(values),
            Meaning::Unclear => unclear += 1,
        }
    }
    let mut note = |number: usize, one: &str, how: &str| {
        if number > 0 {
            notes.push(format!("{id}: {} {how}", count(number, one)));
        }
    };
    note(
        absent,
        "event",
        &format!("where {attribute} has no value, left out of its counts"),
    );
    let unknown = |how: &str| format!("where {attribute} {how}, counted as unclear");
    note(
        unclear,
        "event",
        &unknown("has a value that stands for no single outcome"),
    );
    let how = unknown("has a value that the records do not allow");
    note(
        not_allowed.len(),
        "event",
        &format!("{how}: {}", listed(&not_allowed)),
    );
    note(
        rest_cases.len(),
        "case",
        &format!(
            "where only the default outcome is left, because no test names the value: {}",
            listed(&rest)
        ),
    );
    for (number, one, how) in [
        (
            standing.replaced,
            "event",
            "whose value was given again before the decision, so only the last one counts",
        ),
        (
            standing.unsure,
            "event",
            "where the log does not show whether the decision was made before the value was given again",
        ),
        (
            standing.elsewhere,
            "event",
            "after which the case went on another way, so perhaps no decision was made",
        ),
        (
            standing.stopped,
            "event",
            "after which the log does not show that the case came to the decision, so perhaps none was made",
        ),
        (
            standing.against,
            "case",
            "that went on the way of another outcome than the value stands for",
        ),
        (
            standing.more,
            "case",
            "that passed the decision more often than it has values, and only the values are counted",
        ),
    ] {
        note(number, one, how);
    }
    if taken.is_empty() {
        notes.push(format!("{id}: no event shows an outcome"));
    }
    let of_label = |label: &str| {
        let number = taken.get(label).copied();
        (label.to_owned(), number.unwrap_or_default())
    };
    Decided {
        id: id.to_owned(),
        outcomes: decision.labels().map(of_label).collect(),
        unclear: unclear + not_allowed.len(),
    }
}

/// The values of an attribute of an event, without blank ones.
fn values(event: &Event, attribute: &str) -> Vec<String> {
    let named = event
        .attributes
        .iter()
        .filter(|(name, _)| name == attribute);
    let all = named.map(|(_, value)| value.clone());
    all.filter(|value| !value.trim().is_empty()).collect()
}

/// What the values of an event stand for together. Two of them stand for no single outcome.
fn meaning<'a>(decision: &Decision<'a>, event: &Event, values: &[String]) -> Meaning<'a> {
    match values {
        [value] => decision.meaning(&event.activity, value),
        _ => Meaning::Unclear,
    }
}

/// The most values that one note names.
const NAMED: usize = 10;

/// The values, each with how often it came, the most frequent first.
fn listed(values: &[String]) -> String {
    let mut found: BTreeMap<&str, usize> = BTreeMap::new();
    for value in values {
        *found.entry(value).or_default() += 1;
    }
    let mut found: Vec<(&str, usize)> = found.into_iter().collect();
    found.sort_by_key(|(_, number)| std::cmp::Reverse(*number));
    let one = |(value, number): &(&str, usize)| format!("'{value}' ({number})");
    let mut named: Vec<String> = found.iter().take(NAMED).map(one).collect();
    if found.len() > NAMED {
        named.push(count(found.len() - NAMED, "other value"));
    }
    named.join(", ")
}

/// The events that show a decision, and how many others there are.
struct Standing<'a> {
    /// Each event with the cases in which it counts.
    events: Vec<(&'a Event, BTreeSet<&'a str>)>,
    replaced: usize,
    unsure: usize,
    elsewhere: usize,
    stopped: usize,
    /// How many cases went another way than their value says.
    against: usize,
    /// How many cases passed the split more often than they have values.
    more: usize,
}

/// Which events show a decision. An event of several cases does if it does in one of them.
fn standing<'a>(decision: &Decision<'_>, attribute: &str, events: &[&'a Event]) -> Standing<'a> {
    let is_shown =
        |event: &Event| decision.is_shown_by(event) && !values(event, attribute).is_empty();
    let label = |event: &Event| match meaning(decision, event, &values(event, attribute)) {
        Meaning::Outcome(label) | Meaning::Rest(label) => Some(label),
        Meaning::NotAllowed | Meaning::Unclear => None,
    };
    let mut cases: BTreeMap<&str, Vec<(usize, &Event)>> = BTreeMap::new();
    for (number, event) in events.iter().enumerate() {
        for case in &event.cases {
            cases.entry(case).or_default().push((number, event));
        }
    }
    let mut stands: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
    let [mut unsure, mut elsewhere, mut stopped, mut on_the_way] =
        [(); 4].map(|()| BTreeSet::new());
    let (mut against, mut more) = (0, 0);
    for (name, events) in cases {
        let case = Case::new(events, &decision.flow, is_shown);
        let shown = case.shown(is_shown, label);
        let of_decision = case.events.iter().filter(|(_, event)| is_shown(event));
        for (number, _) in of_decision.filter(|(number, _)| !shown.replaced.contains(number)) {
            stands.entry(*number).or_default().insert(name);
            if !shown.elsewhere.contains(number) && !shown.stopped.contains(number) {
                on_the_way.insert(*number);
            }
        }
        unsure.extend(shown.unsure);
        elsewhere.extend(shown.elsewhere);
        stopped.extend(shown.stopped);
        against += usize::from(shown.is_against);
        more += usize::from(shown.is_more);
    }
    let all = events.iter().filter(|event| is_shown(event)).count();
    // Of the cases of an event, one that did not leave the way is enough
    let in_doubt = |found: &BTreeSet<usize>| found.difference(&on_the_way).count();
    stopped = &stopped - &elsewhere;
    Standing {
        replaced: all - stands.len(),
        unsure: unsure.len(),
        elsewhere: in_doubt(&elsewhere),
        stopped: in_doubt(&stopped),
        events: (stands.into_iter())
            .filter_map(|(number, cases)| Some((*events.get(number)?, cases)))
            .collect(),
        against,
        more,
    }
}

/// The cases that have `activity` and not `missing`, in the order of the log. The names are those that
/// the two have in the log.
fn lack(
    activity: &str,
    missing: &str,
    [names, missing_names]: &[BTreeSet<String>; 2],
    events: &[&Event],
) -> Lack {
    let with = |names: &BTreeSet<String>| {
        let events = events.iter().filter(|e| names.contains(&e.activity));
        events.flat_map(|e| &e.cases).collect::<Vec<&String>>()
    };
    let other: BTreeSet<&String> = with(missing_names).into_iter().collect();
    let mut seen = BTreeSet::new();
    let mut cases = with(names);
    cases.retain(|case| seen.insert(*case));
    Lack {
        activity: activity.to_owned(),
        missing: missing.to_owned(),
        of: cases.len(),
        cases: (cases.into_iter().filter(|case| !other.contains(case)))
            .cloned()
            .collect(),
    }
}

/// How the numbers were made, so that someone else can make them again.
fn settings(log: &EventLog, question: &Question) -> String {
    let mut text = format!(
        "business-process {} import-log. A case is {}. The complete events of the cases are counted by activity name, with no other filter",
        env!("CARGO_PKG_VERSION"),
        log.case_is
    );
    for (id, attribute) in &question.decisions {
        text.extend([". The outcome of ", id, " is read from ", attribute]);
    }
    for (activity, missing) in &question.without {
        text.extend([
            ". Compared: cases with ",
            activity,
            " and those with ",
            missing,
        ]);
    }
    text
}
