//! The counts of a log, held against the records of a process.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use super::outcome::Decision;
use super::{Event, EventLog, LogError, count};
use crate::Records;
use crate::records::Record;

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
}

/// How often one outcome was taken.
#[derive(Debug)]
pub(super) struct Share {
    pub(super) decision: String,
    pub(super) outcome: String,
    pub(super) taken: usize,
    pub(super) decided: usize,
}

impl Share {
    /// The share with four decimals, a half rounded up.
    pub(super) fn value(&self) -> f64 {
        let parts = (self.taken * 20_000 + self.decided) / (2 * self.decided);
        u32::try_from(parts).map_or(1.0, |parts| f64::from(parts) / 10_000.0)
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
    pub(super) activities: Vec<(String, usize)>,
    pub(super) shares: Vec<Share>,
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
        let known: BTreeSet<&str> = (parts.iter())
            .filter(|p| p.kind() == "process-activity")
            .map(|p| p.text("name"))
            .collect();
        let mut notes = log.notes.clone();
        let in_case: Vec<&Event> = log.events.iter().filter(|e| !e.cases.is_empty()).collect();
        let counted: Vec<&Event> = in_case.iter().copied().filter(|e| e.complete).collect();
        notes.extend(left_out(log, &in_case, &counted));

        let activities = tally(&counted);
        let mut shares = Vec::new();
        for (place, (id, attribute)) in question.decisions.iter().enumerate() {
            if question.decisions.iter().take(place).any(|d| d.0 == *id) {
                return Err(LogError::Decision {
                    id: id.clone(),
                    reason: "it is named twice",
                });
            }
            let decision = Decision::find(records, process, &parts, id)?;
            shares.extend(share(&decision, attribute, &counted, &mut notes));
        }
        let is_known =
            |name: &str| known.contains(name) || log.events.iter().any(|e| e.activity == name);
        let mut lacks = Vec::new();
        for (activity, missing) in &question.without {
            if let Some(name) = [activity, missing].into_iter().find(|n| !is_known(n)) {
                return Err(LogError::Activity { name: name.clone() });
            }
            lacks.push(lack(activity, missing, &counted));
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
            activities,
            used_ids: records.iter().map(|r| r.id().to_owned()).collect(),
            shares,
            lacks,
            notes,
        })
    }

    /// What was left out of the counts or looks wrong in the log, one sentence each.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// The numbers as JSON. An outcome has two of them: how often it was taken, and how often the
    /// decision was made.
    pub fn to_json(&self) -> Value {
        let mut outcomes = Map::new();
        for share in &self.shares {
            let decision = outcomes.entry(&share.decision).or_insert_with(|| json!({}));
            decision[&share.outcome] = json!([share.taken, share.decided]);
        }
        let activities: Map<String, Value> = (self.activities.iter())
            .map(|(name, number)| (name.clone(), json!(number)))
            .collect();
        let lack = |l: &Lack| json!({"activity": l.activity, "missing": l.missing, "cases": l.cases, "of": l.of});
        json!({
            "cases": self.cases,
            "started": self.started.map(|t| t.to_string()),
            "ended": self.ended.map(|t| t.to_string()),
            "events_by_activity": activities,
            "outcome_shares": outcomes,
            "unmatched_activities": self.unmatched,
            "without": self.lacks.iter().map(lack).collect::<Vec<_>>(),
            "log_digest": format!("sha256:{}", self.digest),
            "notes": self.notes,
        })
    }
}

/// The process with this `entity_id`, or the only one.
fn process<'a>(records: &'a Records, id: Option<&str>) -> Result<&'a Record, LogError> {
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

/// How often each outcome of a decision was taken. An event without a clear outcome is no decision.
fn share(
    decision: &Decision<'_>,
    attribute: &str,
    events: &[&Event],
    notes: &mut Vec<String>,
) -> Vec<Share> {
    let mut taken: BTreeMap<&str, usize> = BTreeMap::new();
    let mut unclear = 0;
    let values = |event: &Event| -> Vec<String> {
        let named = event
            .attributes
            .iter()
            .filter(|(name, _)| name == attribute);
        let all = named.map(|(_, value)| value.clone());
        all.filter(|value| !value.trim().is_empty()).collect()
    };
    let of_decision = events.iter().filter(|event| decision.is_shown_by(event));
    let absent = of_decision.filter(|event| values(event).is_empty()).count();
    let standing = standing(decision, events, |event| !values(event).is_empty());
    for event in &standing.events {
        match values(event).as_slice() {
            [value] if let Some(label) = decision.outcome(value) => {
                *taken.entry(label).or_default() += 1;
            },
            _ => unclear += 1,
        }
    }
    let id = decision.split.id();
    for (number, how) in [
        (absent, "has no value"),
        (unclear, "has a value that stands for no single outcome"),
    ] {
        if number > 0 {
            let events = count(number, "event");
            notes.push(format!(
                "{id}: {events} where {attribute} {how}, left out of its shares"
            ));
        }
    }
    for (number, how) in [
        (
            standing.replaced,
            "whose value was given again before the decision, so only the last one counts",
        ),
        (
            standing.unsure,
            "where the log does not show whether the decision was made before the value was given again",
        ),
        (
            standing.elsewhere,
            "after which the case went on another way, so perhaps no decision was made",
        ),
    ] {
        if number > 0 {
            notes.push(format!("{id}: {} {how}", count(number, "event")));
        }
    }
    let decided = taken.values().sum();
    if decided == 0 {
        notes.push(format!(
            "{id}: no event shows an outcome, so it has no shares"
        ));
        return Vec::new();
    }
    let one = |label: &str| Share {
        decision: id.to_owned(),
        outcome: label.to_owned(),
        taken: taken.get(label).copied().unwrap_or_default(),
        decided,
    };
    decision.labels().map(one).collect()
}

/// The events that show a decision, and how many others there are.
struct Standing<'a> {
    events: Vec<&'a Event>,
    replaced: usize,
    unsure: usize,
    elsewhere: usize,
}

/// Puts the events of a case in the order of their times. What comes back are the events without
/// a time that have no known place among the others, which are taken out.
fn put_in_order<'a>(
    case: &mut Vec<(usize, &'a Event)>,
    is_shown: impl Fn(&Event) -> bool,
) -> Vec<&'a Event> {
    let has_time = |(_, event): &(usize, &Event)| event.time.is_some();
    if (case.iter()).any(|one| !has_time(one) && is_shown(one.1)) {
        // Without the time of a value the order of the log is all there is
        return Vec::new();
    }
    let moments = (case.iter()).filter_map(|(_, event)| event.time.map(|time| time.moment));
    let is_in_order = moments.is_sorted();
    let first = case.iter().position(has_time);
    let last = case.iter().rposition(has_time);
    // In a log that is in order, an event between two others has its place even without a time
    let is_between = |n: usize| is_in_order && Some(n) > first && Some(n) < last;
    let (kept, out): (Vec<_>, Vec<_>) = (std::mem::take(case).into_iter().enumerate())
        .partition(|(n, one)| has_time(one) || is_between(*n));
    *case = kept.into_iter().map(|(_, one)| one).collect();
    if !is_in_order {
        case.sort_by_key(|(_, event)| event.time.map(|time| time.moment));
    }
    out.into_iter().map(|(_, (_, event))| event).collect()
}

/// Which events show a decision. An event of several cases does if it does in one of them.
fn standing<'a>(
    decision: &Decision<'_>,
    events: &[&'a Event],
    has_value: impl Fn(&Event) -> bool,
) -> Standing<'a> {
    let is_shown = |event: &Event| decision.is_shown_by(event) && has_value(event);
    let mut cases: BTreeMap<&str, Vec<(usize, &Event)>> = BTreeMap::new();
    for (number, event) in events.iter().enumerate() {
        for case in &event.cases {
            cases.entry(case).or_default().push((number, event));
        }
    }
    let [mut stands, mut unsure, mut elsewhere, mut on_the_way] = [(); 4].map(|()| BTreeSet::new());
    for case in cases.values_mut() {
        let passed_over = put_in_order(case, is_shown);
        let mut shown = decision.shown(case, &has_value);
        if passed_over.iter().any(|event| decision.may_pass(event)) {
            // It may have shown that the split came in between
            shown.unsure.extend(&shown.replaced);
        }
        let of_decision = case.iter().filter(|(_, event)| is_shown(event));
        for (number, _) in of_decision.filter(|(number, _)| !shown.replaced.contains(number)) {
            stands.insert(*number);
            if !shown.elsewhere.contains(number) {
                on_the_way.insert(*number);
            }
        }
        unsure.extend(shown.unsure);
        elsewhere.extend(shown.elsewhere);
    }
    let all = events.iter().filter(|event| is_shown(event)).count();
    let standing = (events.iter().enumerate()).filter(|(number, _)| stands.contains(number));
    Standing {
        replaced: all - stands.len(),
        events: standing.map(|(_, event)| *event).collect(),
        unsure: unsure.len(),
        // Of the cases of an event, one that did not leave the way is enough
        elsewhere: elsewhere.difference(&on_the_way).count(),
    }
}

/// The cases that have `activity` and not `missing`, in the order of the log.
fn lack(activity: &str, missing: &str, events: &[&Event]) -> Lack {
    let with = |name: &str| {
        let events = events.iter().filter(|e| e.activity == name);
        events.flat_map(|e| &e.cases).collect::<Vec<&String>>()
    };
    let other: BTreeSet<&String> = with(missing).into_iter().collect();
    let mut seen = BTreeSet::new();
    let mut cases = with(activity);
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
