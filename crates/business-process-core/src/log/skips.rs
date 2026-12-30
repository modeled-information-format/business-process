//! In how many cases an activity was left out, or came too late, although a later one needs it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::flow::{Graph, Steps};
use super::{Event, Time};
use crate::Records;
use crate::records::Record;

/// The counts of one activity.
#[derive(Debug, Default)]
pub(super) struct Skips {
    pub(super) id: String,
    /// The cases that reached a later activity.
    pub(super) cases: usize,
    pub(super) without: usize,
    pub(super) late: usize,
    pub(super) unclear: usize,
}

/// What a case shows about one activity.
enum Shown {
    InTime,
    Unclear,
    Late,
    Skipped,
}

/// The activities with each name in the log, also those inside a subprocess, and those before the
/// process.
type Owners<'a> = BTreeMap<&'a str, Steps>;

/// An activity that a later one needs.
struct Needed<'a> {
    step: &'a Record,
    names: Vec<&'a str>,
    /// The names that stand only for activities that need this one.
    later: BTreeSet<&'a str>,
    /// The names that stand only for activities that lead to this one, and are reached without it.
    earlier: BTreeSet<&'a str>,
    /// The names that stand only for activities that this one needs.
    before: BTreeSet<&'a str>,
    /// Whether the records leave open that a case needed it.
    is_open: bool,
}

/// The events of one case, in the order of the log.
#[derive(Default)]
struct Case<'e> {
    events: Vec<&'e Event>,
    /// The time of the first event, if all times can be compared.
    begins: Option<Time>,
    /// Whether the times agree with the order of the log.
    is_in_order: bool,
    has_unknown_name: bool,
}

/// When an activity happened in any case: the earliest end and the latest beginning of its times, for
/// times without a zone and for those with one.
#[derive(Default)]
struct Seen([Option<(Time, Time)>; 2]);

/// The log, as it is held against one activity.
struct Look<'l, 'a, 'e> {
    needed: &'l Needed<'a>,
    owners: &'l Owners<'a>,
    /// Events of no case that may show the activity.
    loose: Vec<&'e Event>,
    seen: Seen,
}

fn certain(one: &Event, other: &Event) -> bool {
    matches!((one.time, other.time), (Some(one), Some(other)) if one.is_before(other))
}

impl Skips {
    /// Counts the cases for each activity that a later one needs, in the order of the parts.
    /// `is_older` says that the runs followed another version of the process.
    pub(super) fn count(
        records: &Records,
        process: &Record,
        parts: &[&Record],
        events: &[Event],
        is_older: bool,
    ) -> Vec<Self> {
        if !matches!(process.text("flow_style"), "" | "ordered") {
            return Vec::new();
        }
        let graph = Graph::new(records);
        let owners = owners(records, &graph, parts);
        let of_process = |name: &str| {
            parts.iter().any(|part| match part.kind() {
                "process-activity" => part.log_names().contains(&name),
                "process-event" | "decision-point" => part.text("name") == name,
                _ => false,
            })
        };
        let cases = cases(events, of_process);
        let needed = needed(records, process, parts, &graph, &owners);
        let with_id = needed.iter().filter(|n| !n.step.id().is_empty());
        let count = |needed: &Needed<'_>| {
            let look = Look::new(needed, &owners, events);
            let mut skips = Self::default();
            needed.step.id().clone_into(&mut skips.id);
            let shown = cases.iter().filter_map(|case| look.judge(case, is_older));
            shown.for_each(|shown| skips.add(&shown));
            skips
        };
        with_id.map(count).collect()
    }

    const fn add(&mut self, shown: &Shown) {
        self.cases += 1;
        match shown {
            Shown::InTime => {},
            Shown::Unclear => self.unclear += 1,
            Shown::Late => self.late += 1,
            Shown::Skipped => self.without += 1,
        }
    }

    /// The four counts with their names.
    pub(super) fn counts(&self) -> impl Iterator<Item = (String, Value)> {
        let counts = [
            ("case_count", self.cases),
            ("without_count", self.without),
            ("late_count", self.late),
            ("unclear_count", self.unclear),
        ];
        let counts = counts.into_iter();
        counts.map(|(name, number)| (name.to_owned(), json!(number)))
    }
}

/// Which activities have each name. Those of a process that describes a subprocess count too, and
/// those outside the process that lead into it.
fn owners<'a>(records: &'a Records, graph: &Graph<'a>, parts: &[&'a Record]) -> Owners<'a> {
    let mut owners = Owners::new();
    let outside = graph.leading_in(parts).into_iter();
    for step in outside.filter_map(|step| graph.record(step)) {
        if step.kind() == "process-activity" {
            let names = step.log_names().into_iter();
            names.for_each(|name| owners.entry(name).or_default().extend(graph.number(step)));
        }
    }
    let mut seen = BTreeSet::new();
    let mut todo = parts.to_vec();
    while let Some(step) = todo.pop() {
        if step.kind() != "process-activity" || !seen.insert(step.path.as_str()) {
            continue;
        }
        for name in step.log_names() {
            owners.entry(name).or_default().extend(graph.number(step));
        }
        let inside = records.targets(step, "decomposed-as").into_iter();
        todo.extend(inside.flat_map(|process| records.targets(process, "has-element")));
    }
    owners
}

/// The cases of the log.
fn cases(events: &[Event], is_known: impl Fn(&str) -> bool) -> Vec<Case<'_>> {
    let mut known = BTreeMap::new();
    let mut cases: BTreeMap<&str, Case<'_>> = BTreeMap::new();
    for event in events {
        let name = event.activity.as_str();
        let is_known = *known.entry(name).or_insert_with(|| is_known(name));
        for case in &event.cases {
            let case = cases.entry(case).or_default();
            case.events.push(event);
            case.has_unknown_name |= !is_known;
        }
    }
    let mut cases: Vec<Case<'_>> = cases.into_values().collect();
    for case in &mut cases {
        let times: Vec<Time> = case.events.iter().filter_map(|event| event.time).collect();
        let first = times.iter().min_by_key(|time| time.moment).copied();
        let is_like = |first: &Time| times.iter().all(|time| time.has_zone == first.has_zone);
        case.is_in_order = times.is_sorted_by_key(|time| time.moment);
        case.begins = first.filter(|one| times.len() == case.events.len() && is_like(one));
    }
    cases
}

/// The activities of the process that a later one needs.
fn needed<'a>(
    records: &Records,
    process: &Record,
    parts: &[&'a Record],
    graph: &Graph<'_>,
    owners: &Owners<'a>,
) -> Vec<Needed<'a>> {
    let steps = parts
        .iter()
        .filter(|part| part.kind() == "process-activity");
    let steps: Vec<(usize, &Record)> = steps
        .filter_map(|step| Some((graph.number(step)?, *step)))
        .collect();
    let entries = graph.entries(parts);
    let whole = graph.from(&entries);
    let exceptions = || records.iter().filter(|r| r.kind() == "process-exception");
    let is_of_process = |exception: &Record| {
        let of = records.targets(exception, "exception-of");
        of.iter().any(|one| one.path == process.path)
    };
    let is_open = exceptions().any(is_of_process);
    let unhandled: Steps = exceptions()
        .filter(|one| records.targets(one, "handled-by-activity").is_empty())
        .flat_map(|one| records.targets(one, "exception-of"))
        .filter_map(|step| graph.number(step))
        .collect();
    let without = steps.iter().map(|(number, _)| {
        let reached = graph.reached_without(*number, &entries, &whole);
        (*number, reached)
    });
    let without: BTreeMap<usize, Steps> = without.collect();
    let mut found = Vec::new();
    for (number, step) in &steps {
        let Some(reached) = without.get(number) else {
            continue;
        };
        let needs = |one: &usize| one != number && whole.contains(one) && !reached.contains(one);
        let needing: Steps = (steps.iter().map(|(one, _)| *one)).filter(needs).collect();
        if needing.is_empty() {
            continue;
        }
        let only = |are: &dyn Fn(&usize) -> bool| -> BTreeSet<&'a str> {
            let names = owners.iter().filter(|(_, steps)| steps.iter().all(are));
            names.map(|(name, _)| *name).collect()
        };
        let is_earlier = |one: &usize| {
            one != number && reached.contains(one) && graph.after(*one).contains(number)
        };
        let is_needed = |one: &usize| {
            one != number && (without.get(one)).is_some_and(|reached| !reached.contains(number))
        };
        found.push(Needed {
            step,
            names: step.log_names(),
            later: only(&|one| needing.contains(one)),
            earlier: only(&is_earlier),
            before: only(&is_needed),
            is_open: is_open
                || step.text("activity_type") == "subprocess"
                || !records.targets(step, "decomposed-as").is_empty()
                || unhandled
                    .iter()
                    .any(|one| one == number || reached.contains(one)),
        });
    }
    found
}

impl Seen {
    fn of(times: impl Iterator<Item = Time>) -> Self {
        let mut all = Self::default();
        for time in times {
            let [without, with] = &mut all.0;
            let seen = if time.has_zone { with } else { without };
            let (ends, begins) = seen.get_or_insert((time, time));
            if time.last < ends.last {
                *ends = time;
            }
            if time.moment > begins.moment {
                *begins = time;
            }
        }
        all
    }

    fn is_before(&self, time: Time) -> bool {
        let mut seen = self.0.iter().flatten();
        seen.any(|(ends, _)| ends.is_before(time))
    }

    fn is_after(&self, time: Time) -> bool {
        let mut seen = self.0.iter().flatten();
        seen.any(|(_, begins)| time.is_before(*begins))
    }
}

impl<'l, 'a, 'e> Look<'l, 'a, 'e> {
    fn new(needed: &'l Needed<'a>, owners: &'l Owners<'a>, events: &'e [Event]) -> Self {
        let mut look = Self {
            needed,
            owners,
            loose: Vec::new(),
            seen: Seen::default(),
        };
        let (loose, in_case): (Vec<&Event>, Vec<&Event>) = (events.iter())
            .filter(|event| look.may_show(event))
            .partition(|event| event.cases.is_empty());
        look.loose = loose;
        let clear = in_case.iter().filter(|e| e.complete && look.is_clear(e));
        look.seen = Seen::of(clear.filter_map(|event| event.time));
        look
    }

    /// Whether an event may be one of the activity: it has one of its names in the log, or its own.
    fn may_show(&self, event: &Event) -> bool {
        let name = event.activity.as_str();
        self.needed.names.contains(&name) || self.needed.step.text("name") == name
    }

    /// Whether the name of an event belongs to this activity, and to no other one.
    fn is_clear(&self, event: &Event) -> bool {
        let name = event.activity.as_str();
        let owners = self.owners.get(name).map_or(0, BTreeSet::len);
        owners == 1 && self.needed.names.contains(&name)
    }

    /// What a case shows about the activity. `None` if the case did not reach a later one.
    fn judge(&self, case: &Case<'_>, is_older: bool) -> Option<Shown> {
        let done = case.events.iter().enumerate().filter(|(_, e)| e.complete);
        let later: Vec<(usize, &Event)> = done
            .clone()
            .filter(|(_, event)| self.needed.later.contains(event.activity.as_str()))
            .map(|(place, event)| (place, *event))
            .collect();
        let has_all_times = later.iter().all(|(_, event)| event.time.is_some());
        let first = if has_all_times {
            let moment = |event: &Event| event.time.map(|time| time.moment);
            later.iter().min_by_key(|(_, event)| moment(event))
        } else {
            later.first()
        };
        let (place, first) = *first?;
        let zones = later.iter().filter_map(|(_, event)| event.time);
        let zones: BTreeSet<bool> = zones.map(|time| time.has_zone).collect();
        if zones.len() > 1 {
            return Some(Shown::Unclear);
        }
        let is_before = |(at, event): &(usize, &&Event)| {
            let has_no_time = !has_all_times || event.time.is_none();
            (has_all_times && certain(event, first))
                || (has_no_time && case.is_in_order && *at < place)
        };
        if done
            .clone()
            .any(|one| self.is_clear(one.1) && is_before(&one))
        {
            return Some(Shown::InTime);
        }
        let own: Vec<&&Event> = case.events.iter().filter(|e| self.may_show(e)).collect();
        let is_doubted = |event: &&&Event| !self.is_clear(event) || !certain(first, event);
        if !has_all_times
            || is_older
            || self.needed.is_open
            || own.iter().any(is_doubted)
            || (!own.is_empty() && !own.iter().any(|event| event.complete))
            || self.may_be_elsewhere(case, first)
            || !self.is_shown_around(case, first)
        {
            return Some(Shown::Unclear);
        }
        Some(if own.is_empty() {
            Shown::Skipped
        } else {
            Shown::Late
        })
    }

    /// Whether the activity may be in the log as an event of no case, or under another name.
    fn may_be_elsewhere(&self, case: &Case<'_>, first: &Event) -> bool {
        // Otherwise the case may have begun with the event of no case
        let has_begun = case.events.iter().any(|event| {
            let name = event.activity.as_str();
            event.complete && self.needed.before.contains(name) && certain(event, first)
        });
        let is_outside = |event: &&Event| {
            let time = event.time.zip(case.begins).filter(|_| has_begun);
            certain(first, event) || time.is_some_and(|(time, begins)| time.is_before(begins))
        };
        let has_list = !self.needed.step.list("log_names").is_empty();
        !self.loose.iter().all(is_outside) || (case.has_unknown_name && !has_list)
    }

    /// Whether the log has the activity both before and after the time when this case needed it.
    fn is_shown_around(&self, case: &Case<'_>, first: &Event) -> bool {
        let mut earlier = case.events.iter().filter(|event| {
            event.complete
                && self.needed.earlier.contains(event.activity.as_str())
                && certain(event, first)
        });
        earlier.any(|event| event.time.is_some_and(|time| self.seen.is_before(time)))
            && first.time.is_some_and(|time| self.seen.is_after(time))
    }
}
