//! Where the steps of a process lie, and how they lie seen from one split.

use std::collections::{BTreeMap, BTreeSet};

use super::Event;
use crate::Records;
use crate::records::Record;
use crate::rules::{comparable, handlers};

/// The steps that the flow leads to, by their number.
pub(super) type Steps = BTreeSet<usize>;

/// Which step leads to which, over all records.
pub(super) struct Graph<'a> {
    all: Vec<&'a Record>,
    numbers: BTreeMap<&'a str, usize>,
    /// The steps that a link leads to from each step, without the ways that an exception takes.
    plain: Vec<Vec<usize>>,
    /// The activities that handle the exceptions of each step.
    handled: Vec<Vec<usize>>,
    /// The steps that come straight after each step, in either way.
    next: Vec<Vec<usize>>,
    /// The joins that wait for every way that leads to them.
    waiting: Steps,
}

/// The flow of a process, seen from one split.
pub(super) struct Flow<'a> {
    split: usize,
    /// The names of each step that is an activity.
    activities: Vec<Option<Vec<&'a str>>>,
    graph: Graph<'a>,
    /// The steps that each step leads to without passing the split on the way.
    leads: Vec<Steps>,
    forks: Vec<Fork>,
    /// The first step of the way of each outcome. Empty if the records do not say it for all.
    ways: BTreeMap<&'a str, usize>,
    /// What a case can reach from the start of the process without passing the split.
    from_start: Steps,
    /// The activities of the process with each name. Empty for a process without an order.
    places: BTreeMap<&'a str, Vec<usize>>,
}

/// A split where several ways are taken at once.
struct Fork {
    step: usize,
    /// For each way, the steps on it that come without passing the decision.
    on: Vec<Steps>,
    /// For each way, the steps that are on no other one.
    own: Vec<Steps>,
}

impl<'a> Graph<'a> {
    pub(super) fn new(records: &'a Records) -> Self {
        let all: Vec<&Record> = records.iter().collect();
        let numbers = numbered(&all);
        let handlers = handlers(records);
        let plain: Vec<Vec<usize>> = all.iter().map(|r| after(records, &numbers, r)).collect();
        let handled = all.iter().map(|record| {
            let handlers = handlers.get(record.path.as_str()).into_iter().flatten();
            let handlers = handlers.filter_map(|by| numbers.get(by.path.as_str()).copied());
            handlers.collect::<Vec<usize>>()
        });
        let handled: Vec<Vec<usize>> = handled.collect();
        let next = plain.iter().zip(&handled);
        let waiting = all.iter().enumerate();
        Self {
            next: next
                .map(|(plain, handled)| [&plain[..], handled].concat())
                .collect(),
            waiting: waiting
                .filter(|(_, record)| is_gateway(record, "join", &["parallel"]))
                .map(|(number, _)| number)
                .collect(),
            all,
            numbers,
            plain,
            handled,
        }
    }

    pub(super) fn number(&self, record: &Record) -> Option<usize> {
        self.numbers.get(record.path.as_str()).copied()
    }

    /// The steps among these parts of a process, by their number.
    fn steps(&self, parts: &[&Record]) -> Steps {
        let steps = parts.iter().filter(|part| is_step(part));
        steps.filter_map(|part| self.number(part)).collect()
    }

    /// The steps of the process with these parts that no step leads to.
    fn starts(&self, parts: &[&Record]) -> Vec<usize> {
        let led_to: Steps = self.next.iter().flatten().copied().collect();
        self.steps(parts).difference(&led_to).copied().collect()
    }

    /// Every step at which a case can come into the process with these parts: also a start event to
    /// which a step leads, and a step to which one outside the process leads.
    pub(super) fn entries(&self, parts: &[&Record]) -> Vec<usize> {
        let steps = self.steps(parts);
        let all = self.all.iter().zip(&self.next).enumerate();
        let outside = all.filter(|(from, (record, _))| is_step(record) && !steps.contains(from));
        let mut entries: Steps = outside.flat_map(|(_, (_, to))| to).copied().collect();
        let events = parts.iter().filter(|part| {
            part.kind() == "process-event" && part.text("event_position") == "start"
        });
        entries.extend(events.filter_map(|event| self.number(event)));
        entries.retain(|step| steps.contains(step));
        entries.extend(self.starts(parts));
        entries.into_iter().collect()
    }

    /// The steps outside the process with these parts from which the flow leads into it.
    pub(super) fn leading_in(&self, parts: &[&Record]) -> Steps {
        let steps = self.steps(parts);
        let mut found = Steps::new();
        loop {
            let all = self.all.iter().zip(&self.next).enumerate();
            let new = all.filter(|(from, (record, to))| {
                is_step(record)
                    && !steps.contains(from)
                    && !found.contains(from)
                    && to.iter().any(|to| steps.contains(to) || found.contains(to))
            });
            let mut new: Steps = new.map(|(from, _)| from).collect();
            if new.is_empty() {
                return found;
            }
            found.append(&mut new);
        }
    }

    pub(super) fn record(&self, number: usize) -> Option<&'a Record> {
        self.all.get(number).copied()
    }

    /// These steps and all that they lead to.
    pub(super) fn from(&self, steps: &[usize]) -> Steps {
        reach(&self.next, steps, &[])
    }

    /// All that a step leads to.
    pub(super) fn after(&self, step: usize) -> Steps {
        self.from(self.next.get(step).map_or(&[], Vec::as_slice))
    }

    /// What the flow reaches from the entries if a step is taken out. `whole` is what the entries lead
    /// to with it. Where the flow comes to the step, its exceptions can still happen.
    pub(super) fn reached_without(&self, out: usize, entries: &[usize], whole: &Steps) -> Steps {
        let handled = self.handled.get(out).into_iter().flatten();
        let mut reached = Steps::new();
        loop {
            let next = reached.iter().filter_map(|step| self.next.get(*step));
            let mut found: Steps = next.flatten().chain(entries).copied().collect();
            if found.remove(&out) {
                found.extend(handled.clone().filter(|step| **step != out));
            }
            found.retain(|step| {
                !reached.contains(step)
                    && (!self.waiting.contains(step) || self.has_every_way(*step, whole, &reached))
            });
            if found.is_empty() {
                return reached;
            }
            reached.append(&mut found);
        }
    }

    /// Whether each of the steps before a join that lie `on_the_way` was reached.
    fn has_every_way(&self, join: usize, on_the_way: &Steps, reached: &Steps) -> bool {
        let is_before = |step: &&usize| self.next.get(**step).is_some_and(|to| to.contains(&join));
        let mut before = on_the_way.iter().filter(is_before);
        before.all(|step| reached.contains(step))
    }
}

impl<'a> Flow<'a> {
    /// The flow of the process with these parts. Steps that the process does not name count too,
    /// so that a missing name does not cut the flow.
    pub(super) fn new(
        records: &'a Records,
        parts: &[&'a Record],
        split: &'a Record,
        is_ordered: bool,
    ) -> Self {
        let graph = Graph::new(records);
        let number = |record: &&Record| graph.number(record);
        let here = number(&split).unwrap_or(0);
        let mut ways = BTreeMap::new();
        for outcome in split.list("outcomes") {
            let target = outcome["target_id"].as_str().map(comparable);
            let to = records.targets(split, "followed-by").into_iter();
            let mut to = to.filter(|to| Some(comparable(to.name())) == target);
            if let (Some(label), Some(to)) = (outcome["label"].as_str(), to.next()) {
                ways.extend(number(&to).map(|to| (label, to)));
            }
        }
        if ways.len() < split.list("outcomes").len() {
            ways.clear();
        }
        let mut places: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for part in parts.iter().filter(|p| is_ordered && is_activity(p)) {
            for name in part.log_names() {
                places.entry(name).or_default().extend(number(part));
            }
        }
        let next = &graph.next;
        Self {
            split: here,
            activities: (graph.all.iter())
                .map(|record| is_activity(record).then(|| record.log_names()))
                .collect(),
            leads: next.iter().map(|to| reach(next, to, &[here])).collect(),
            forks: forks(&graph.all)
                .map(|step| Fork::new(next, &graph.plain, step, here))
                .collect(),
            from_start: reach(next, &graph.starts(parts), &[here]),
            ways,
            places,
            graph,
        }
    }

    /// The activities that an event can stand for: several if they share its name.
    fn places(&self, event: &Event) -> &[usize] {
        let places = self.places.get(event.activity.as_str());
        places.map_or(&[], Vec::as_slice)
    }

    fn leads(&self, from: usize, to: usize) -> bool {
        self.leads
            .get(from)
            .is_some_and(|led_to| led_to.contains(&to))
    }

    /// Whether the split leads to a step.
    fn is_after(&self, step: usize) -> bool {
        self.leads(self.split, step)
    }

    /// Whether the process has no order, or not this activity.
    pub(super) fn is_unknown(&self, event: &Event) -> bool {
        self.places(event).is_empty()
    }

    /// Whether the split leads to an activity with the name of the event.
    pub(super) fn may_follow(&self, event: &Event) -> bool {
        self.places(event).iter().any(|to| self.is_after(*to))
    }

    /// Whether one event leads to another without passing the split. `None` if that is so only
    /// for some of the activities with their names.
    fn leads_to(&self, from: &Event, to: &Event) -> Option<bool> {
        self.for_each(from, to, |from, to| self.leads(from, to))
    }

    /// Whether another event can come after one without passing the split: the one leads to it, or
    /// they run beside each other. `None` if that is so only for some of the activities.
    pub(super) fn needs_no_split(&self, from: &Event, to: &Event) -> Option<bool> {
        self.for_each(from, to, |from, to| self.is_same_round(from, to))
    }

    fn for_each(
        &self,
        from: &Event,
        to: &Event,
        is: impl Fn(usize, usize) -> bool,
    ) -> Option<bool> {
        let is = &is;
        let pairs = (self.places(to).iter())
            .flat_map(|to| (self.places(from).iter()).map(move |from| is(*from, *to)));
        all_or_none(pairs)
    }

    fn is_same_round(&self, from: usize, to: usize) -> bool {
        self.leads(from, to) || self.is_beside(from, to)
    }

    /// Whether two steps run at the same time on two ways of a fork.
    fn is_beside(&self, one: usize, other: usize) -> bool {
        self.forks.iter().any(|fork| fork.are_beside(one, other))
    }

    /// Whether the split lies between two events, whatever way the case took. `None` if the names
    /// of the activities leave it open.
    pub(super) fn passes(&self, from: &Event, to: &Event) -> Option<bool> {
        let shows = |to: &usize| {
            let leads = self
                .places(from)
                .iter()
                .map(|from| self.is_same_round(*from, *to));
            match (self.is_after(*to), all_or_none(leads)) {
                (false, _) | (_, Some(true)) => Some(false),
                (true, Some(false)) => Some(true),
                (true, None) => None,
            }
        };
        let all: Vec<Option<bool>> = self.places(to).iter().map(shows).collect();
        match all.first() {
            Some(first) if all.iter().all(|one| one == first) => *first,
            Some(_) => None,
            None => Some(false),
        }
    }

    /// Whether the case went on where a way leads that does not pass the split.
    pub(super) fn goes_elsewhere(&self, from: &Event, to: &Event) -> bool {
        let is_beside = |to: usize| {
            (self.places(from).iter()).any(|from| {
                (self.forks.iter())
                    .any(|f| self.leads(*from, f.step) && f.has_beside(to, self.split))
            })
        };
        let mut places = self.places(to).iter();
        self.leads_to(from, to) == Some(true)
            && places.all(|to| !self.leads(*to, self.split) && !is_beside(*to))
    }

    /// Whether an event shows that the case passed the split once more, after the events `since`
    /// the last time. One of these has to lead there by way of the split only, and each one after
    /// it has to run beside it or beside the event. Without such events, the start of the process
    /// decides. `comes_after` says whether the event is later than an earlier one.
    pub(super) fn is_new_pass(
        &self,
        since: &[&Event],
        event: &Event,
        comes_after: impl Fn(&Event) -> bool,
    ) -> bool {
        let places = self.places(event);
        if places.is_empty() || !places.iter().all(|to| self.is_after(*to)) {
            return false;
        }
        if since.is_empty() {
            return self.from_start.contains(&self.split)
                && !places.iter().any(|to| self.from_start.contains(to));
        }
        let leads_by_split = |one: &Event| {
            self.places(one).iter().all(|from| {
                self.leads(*from, self.split) && !places.iter().any(|to| self.leads(*from, *to))
            })
        };
        let mut later: Vec<&Event> = Vec::new();
        for one in since
            .iter()
            .rev()
            .filter(|one| !self.are_beside(one, event))
        {
            if leads_by_split(one) && later.iter().all(|other| self.are_beside(one, other)) {
                return comes_after(one);
            }
            later.push(one);
        }
        false
    }

    /// Whether two events run at the same time on two ways of a fork.
    fn are_beside(&self, one: &Event, other: &Event) -> bool {
        let others = self.places(other);
        (self.places(one).iter()).any(|one| others.iter().any(|other| self.is_beside(*one, *other)))
    }

    /// Whether the way of the outcome with this label leads to an event. Yes if the records do not
    /// say which way it takes, or if no way leads there.
    pub(super) fn is_on_way(&self, label: &str, event: &Event) -> bool {
        let is_on = |way: usize| {
            let mut places = self.places(event).iter();
            places.any(|to| *to == way || (way != self.split && self.leads(way, *to)))
        };
        let (mut own, mut any) = (self.ways.is_empty(), false);
        for (of, way) in &self.ways {
            any |= is_on(*way);
            own |= *of == label && is_on(*way);
        }
        own || !any
    }

    /// Whether the case can have reached the split after an event, if it did only the activities
    /// with these names. If several activities share the name of the event, one of them is enough.
    pub(super) fn is_reached(&self, from: &Event, done: &BTreeSet<&str>) -> bool {
        let mut places = self.places(from).iter();
        places.any(|from| self.is_reached_from(*from, done))
    }

    fn is_reached_from(&self, from: usize, done: &BTreeSet<&str>) -> bool {
        let mut reached = Steps::from([from]);
        let on_the_way = self.leads.get(from).cloned().unwrap_or_default();
        loop {
            let has = |step: usize| {
                let is_done = |names: &Vec<&str>| names.iter().any(|name| done.contains(name));
                let names = self.activities.get(step);
                names.is_some_and(|names| names.as_ref().is_none_or(is_done))
                    && (!self.graph.waiting.contains(&step)
                        || self.graph.has_every_way(step, &on_the_way, &reached))
            };
            let after = reached
                .iter()
                .filter_map(|step| self.graph.next.get(*step))
                .flatten();
            let new: Vec<usize> = (after.copied())
                .filter(|step| !reached.contains(step) && has(*step))
                .collect();
            if new.is_empty() || reached.contains(&self.split) {
                return reached.contains(&self.split);
            }
            reached.extend(new);
        }
    }
}

/// How two steps lie in a process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Relation {
    /// The first one comes before the other.
    Before,
    /// The other one comes before the first.
    After,
    /// They run at the same time.
    Beside,
    /// Each leads to the other.
    Loop,
    /// Neither leads to the other.
    Apart,
}

impl Relation {
    /// Whether this says which one comes first, or that none does.
    pub(crate) const fn is_known(self) -> bool {
        matches!(self, Self::Before | Self::After | Self::Beside)
    }
}

/// The order of all steps by their `followed-by` links alone, without the ways of exceptions.
pub(crate) struct Order<'a> {
    numbers: BTreeMap<&'a str, usize>,
    leads: Vec<Steps>,
    forks: Vec<Fork>,
}

impl<'a> Order<'a> {
    pub(crate) fn new(records: &'a Records) -> Self {
        let all: Vec<&Record> = records.iter().collect();
        let numbers = numbered(&all);
        let next: Vec<Vec<usize>> = all.iter().map(|r| after(records, &numbers, r)).collect();
        let forks = forks(&all).map(|step| Fork::new(&next, &next, step, step));
        Self {
            leads: next.iter().map(|to| reach(&next, to, &[])).collect(),
            forks: forks.collect(),
            numbers,
        }
    }

    pub(crate) fn relation(&self, one: &Record, other: &Record) -> Relation {
        let number = |record: &Record| self.numbers.get(record.path.as_str()).copied();
        let (Some(one), Some(other)) = (number(one), number(other)) else {
            return Relation::Apart;
        };
        if self.forks.iter().any(|fork| fork.are_beside(one, other)) {
            return Relation::Beside;
        }
        let leads = |from: usize, to| self.leads.get(from).is_some_and(|all| all.contains(&to));
        match (leads(one, other), leads(other, one)) {
            (true, false) => Relation::Before,
            (false, true) => Relation::After,
            (true, true) => Relation::Loop,
            (false, false) => Relation::Apart,
        }
    }
}

/// The number of each record, by its file.
fn numbered<'a>(all: &[&'a Record]) -> BTreeMap<&'a str, usize> {
    let all = all.iter().enumerate();
    all.map(|(number, record)| (record.path.as_str(), number))
        .collect()
}

/// The steps that a `followed-by` link of a record leads to.
fn after(records: &Records, numbers: &BTreeMap<&str, usize>, record: &Record) -> Vec<usize> {
    let to = records.targets(record, "followed-by").into_iter();
    to.filter_map(|to| numbers.get(to.path.as_str()).copied())
        .collect()
}

fn is_gateway(record: &Record, direction: &str, kinds: &[&str]) -> bool {
    record.kind() == "decision-point"
        && record.text("direction") == direction
        && kinds.contains(&record.text("gateway_kind"))
}

/// The splits where several ways are taken at once.
fn forks(all: &[&Record]) -> impl Iterator<Item = usize> {
    let all = all.iter().enumerate();
    all.filter(|(_, record)| is_gateway(record, "split", &["parallel", "inclusive"]))
        .map(|(number, _)| number)
}

impl Fork {
    /// `plain` is the flow without exceptions. Where the ways meet is a matter of the plan, so an
    /// exception does not change it.
    fn new(next: &[Vec<usize>], plain: &[Vec<usize>], step: usize, split: usize) -> Self {
        let ways = plain.get(step).map_or(&[][..], Vec::as_slice);
        let on_way = |way: usize, ends: &[usize]| {
            // Nothing after the end belongs to the way, so not after its first step either
            reach(next, &[way], ends)
        };
        let end = meeting(plain, step, ways).unwrap_or(step);
        let whole: Vec<Steps> = ways.iter().map(|way| on_way(*way, &[end, step])).collect();
        let is_own = |place: usize, one: usize| {
            let mut others = whole
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != place);
            others.all(|(_, other)| !other.contains(&one))
        };
        Self {
            step,
            on: ways.iter().map(|way| on_way(*way, &[split])).collect(),
            own: (whole.iter().enumerate())
                .map(|(place, all)| {
                    (all.iter().copied())
                        .filter(|s| is_own(place, *s))
                        .collect()
                })
                .collect(),
        }
    }

    /// Whether a step is on one of the ways, while another way leads to the split, and to the step
    /// only by way of it. Where the ways meet again before the split, this ends.
    fn has_beside(&self, step: usize, split: usize) -> bool {
        self.on.iter().any(|way| way.contains(&step))
            && (self.on.iter()).any(|way| way.contains(&split) && !way.contains(&step))
    }

    /// Whether two steps are on two ways that are taken at the same time.
    fn are_beside(&self, one: usize, other: usize) -> bool {
        let way_of = |step: usize| self.own.iter().position(|way| way.contains(&step));
        matches!((way_of(one), way_of(other)), (Some(one), Some(other)) if one != other)
    }
}

/// Not the records beside the flow, such as that of the process itself.
pub(crate) fn is_step(record: &Record) -> bool {
    let kinds = ["process-activity", "process-event", "decision-point"];
    kinds.contains(&record.kind())
}

fn is_activity(record: &Record) -> bool {
    record.kind() == "process-activity"
}

/// These steps and all that they lead to. The steps after one of the `ends` are found
/// only by another way.
fn reach(next: &[Vec<usize>], from: &[usize], ends: &[usize]) -> Steps {
    let mut seen = Steps::new();
    let mut todo = from.to_vec();
    while let Some(step) = todo.pop() {
        if seen.insert(step) && !ends.contains(&step) {
            todo.extend(next.get(step).into_iter().flatten());
        }
    }
    seen
}

/// The first step that every way from a fork has to pass, whether it goes on to an end of the
/// process or back to the fork. `None` if there is none.
fn meeting(next: &[Vec<usize>], fork: usize, ways: &[usize]) -> Option<usize> {
    let is_last = |step: &usize| *step == fork || next.get(*step).is_none_or(Vec::is_empty);
    let mut on_all = ways.iter().map(|way| reach(next, &[*way], &[fork]));
    let first = on_all.next()?;
    let on_all = on_all.fold(first, |all, one| all.intersection(&one).copied().collect());
    let has_to_be_passed = |step: &usize| {
        let before = reach(next, ways, &[*step]);
        !before.iter().any(|one| one != step && is_last(one))
    };
    let passed: Steps = (on_all.into_iter())
        .filter(|step| *step != fork && has_to_be_passed(step))
        .collect();
    let is_first = |step: &usize| {
        let before = reach(next, ways, &[*step]);
        !before.iter().any(|one| one != step && passed.contains(one))
    };
    passed.iter().copied().find(is_first)
}

/// What all of these say, or `None` if they differ. Nothing says no.
fn all_or_none(mut all: impl Iterator<Item = bool>) -> Option<bool> {
    let first = all.next().unwrap_or(false);
    all.all(|one| one == first).then_some(first)
}
