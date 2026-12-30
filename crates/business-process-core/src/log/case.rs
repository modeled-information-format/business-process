//! Which values of one case count for a decision, and what the case leaves open.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;

use super::Event;
use super::flow::Flow;

/// The events of one case, seen from one decision.
pub(super) struct Case<'e, 'f> {
    /// The events in the order in which they happened, as far as it is known. Each has its number
    /// in the log.
    pub(super) events: Vec<(usize, &'e Event)>,
    /// Events without a time that have no known place among the others.
    pub(super) passed_over: Vec<&'e Event>,
    /// Whether the times of the events agree with the order of the log.
    is_in_order: bool,
    /// Whether an event that was passed over may show the split.
    is_open: bool,
    /// The events by their moment and name. Three of each are enough: two values, and another one.
    at: BTreeMap<Timestamp, BTreeMap<&'e str, Vec<&'e Event>>>,
    flow: &'f Flow<'f>,
}

/// What a case shows about a decision.
#[derive(Default)]
pub(super) struct Shown {
    /// Events whose value was given again before the split, so that the last one counts.
    pub(super) replaced: BTreeSet<usize>,
    /// Events where the log does not show whether the split was reached before the next one.
    pub(super) unsure: BTreeSet<usize>,
    /// Events after which the case went on where no way from the split has to lead.
    pub(super) elsewhere: BTreeSet<usize>,
    /// Events after which the case ended before the split.
    pub(super) stopped: BTreeSet<usize>,
    /// Whether the case went the way of another outcome than its value stands for.
    pub(super) is_against: bool,
    /// Whether the case passed the split more often than it has values.
    pub(super) is_more: bool,
}

/// What comes after one value: the events before the next one, and the next one.
struct After<'c, 'e> {
    value: &'e Event,
    between: &'c [(usize, &'e Event)],
    next: Option<&'e Event>,
}

const fn moment(event: &Event) -> Option<Timestamp> {
    match event.time {
        Some(time) => Some(time.moment),
        None => None,
    }
}

impl<'e, 'f> Case<'e, 'f> {
    /// Puts the events of a case in the order of their times. If a value has no time, the order of
    /// the log is all there is.
    pub(super) fn new(
        mut events: Vec<(usize, &'e Event)>,
        flow: &'f Flow<'f>,
        is_value: impl Fn(&Event) -> bool,
    ) -> Self {
        let is_in_order = (events.iter().filter_map(|(_, event)| moment(event))).is_sorted();
        let mut passed_over = Vec::new();
        let has_time = |(_, event): &(usize, &Event)| event.time.is_some();
        if !events.iter().any(|one| !has_time(one) && is_value(one.1)) {
            let first = events.iter().position(has_time);
            let last = events.iter().rposition(has_time);
            // In a log that is in order, an event between two others has its place without a time
            let is_between = |n: usize| is_in_order && Some(n) > first && Some(n) < last;
            let (kept, out): (Vec<_>, Vec<_>) = (events.into_iter().enumerate())
                .partition(|(n, one)| has_time(one) || is_between(*n));
            events = kept.into_iter().map(|(_, one)| one).collect();
            passed_over.extend(out.into_iter().map(|(_, (_, event))| event));
            if !is_in_order {
                events.sort_by_key(|(_, event)| moment(event));
            }
        }
        let mut at: BTreeMap<_, BTreeMap<&str, Vec<&Event>>> = BTreeMap::new();
        for (_, event) in &events {
            if let Some(time) = moment(event) {
                let names = at.entry(time).or_default();
                let same = names.entry(&event.activity).or_default();
                same.extend((same.len() < 3).then_some(event));
            }
        }
        Self {
            is_open: passed_over.iter().any(|event| flow.may_follow(event)),
            at,
            events,
            passed_over,
            is_in_order,
            flow,
        }
    }

    /// Which values show no decision of their own, and what else is not as it should be. `label`
    /// gives the outcome that a value stands for.
    ///
    /// A value counts if the split was reached with it. So of two values one after the other, the
    /// first counts only if the split came in between.
    pub(super) fn shown<'a>(
        &self,
        is_value: impl Fn(&Event) -> bool,
        label: impl Fn(&Event) -> Option<&'a str>,
    ) -> Shown {
        let mut shown = Shown::default();
        let values: Vec<usize> = (self.events.iter().enumerate())
            .filter(|(_, (_, event))| is_value(event))
            .map(|(place, _)| place)
            .collect();
        let mut ends = values.iter().skip(1);
        for place in &values {
            let end = ends.next().copied();
            let rest = self.events.get(*place..end.unwrap_or(self.events.len()));
            let Some(((number, value), between)) = rest.and_then(<[_]>::split_first) else {
                continue;
            };
            let next = end.and_then(|end| Some(self.events.get(end)?.1));
            let after = After {
                value,
                between,
                next,
            };
            self.judge(*place, *number, &after, &mut shown);
            shown.is_against |= label(value).is_some_and(|label| self.is_against(&after, label));
        }
        let all: Vec<&Event> = self.events.iter().map(|(_, event)| *event).collect();
        shown.is_more = self.sure_passes(&all) > values.len() - shown.replaced.len();
        shown
    }

    /// Whether the value with this number counts, and how sure that is.
    fn judge(&self, place: usize, number: usize, after: &After<'_, 'e>, shown: &mut Shown) {
        let value = after.value;
        let passing: Vec<Option<bool>> = (after.between.iter())
            .map(|(_, event)| self.flow.passes(value, event))
            .collect();
        let is_passed = passing.contains(&Some(true));
        let mut is_replaced = false;
        if let Some(next) = after.next {
            let is_sure;
            (is_replaced, is_sure) = if is_passed {
                (false, self.is_passed_inside(after))
            } else {
                let (is_replaced, is_sure) = self.replaces(value, next);
                let may_have_passed =
                    || passing.contains(&None) || self.may_have_passed(value, next);
                (is_replaced, is_sure && !(is_replaced && may_have_passed()))
            };
            let has_order =
                matches!((moment(value), moment(next)), (Some(one), Some(next)) if one < next);
            shown
                .unsure
                .extend((!is_sure || !has_order).then_some(number));
        }
        shown.replaced.extend(is_replaced.then_some(number));
        if is_replaced || is_passed {
            return;
        }
        let mut between = after.between.iter();
        if between.any(|(_, event)| self.flow.goes_elsewhere(value, event)) {
            shown.elsewhere.insert(number);
        } else if after.next.is_none() && !passing.contains(&None) && !self.is_reached(place, value)
        {
            shown.stopped.insert(number);
        }
    }

    /// Whether `next` gives the value again before the split, and whether that is sure.
    fn replaces(&self, value: &Event, next: &Event) -> (bool, bool) {
        let is_after = self.flow.may_follow(next);
        match self.flow.needs_no_split(value, next) {
            _ if self.flow.is_unknown(next) => (true, false),
            // Only by way of the split, or in a way that the records do not have
            Some(false) => (false, is_after),
            Some(true) => (true, !is_after),
            None => (true, false),
        }
    }

    /// Whether an event that shows the split lies between the two values for certain.
    fn is_passed_inside(&self, after: &After<'_, 'e>) -> bool {
        let mut between = after.between.iter().map(|(_, event)| *event);
        between.any(|event| {
            self.is_inside(event, after) && self.flow.passes(after.value, event) == Some(true)
        })
    }

    /// Whether an event lies between the two values for certain, and not at the moment of one. The
    /// next value itself only has to come after the first.
    fn is_inside(&self, event: &Event, after: &After<'_, '_>) -> bool {
        let is_next = after.next.is_some_and(|next| std::ptr::eq(next, event));
        let Some(time) = moment(event) else {
            return self.is_in_order && !is_next;
        };
        let is_before_next = || after.next.and_then(moment).is_some_and(|next| time < next);
        moment(after.value).is_some_and(|value| value < time)
            && (is_next || after.next.is_none() || is_before_next())
    }

    /// Whether an event whose place is not known may show that the split came between two values:
    /// one without a time, or one at the moment of a value.
    fn may_have_passed(&self, value: &Event, next: &Event) -> bool {
        let mut tied = [value, next].into_iter().filter_map(moment);
        self.is_open
            || tied.any(|time| {
                let names = self.at.get(&time).into_iter().flat_map(BTreeMap::values);
                let is_one = |event: &Event| [value, next].iter().any(|v| std::ptr::eq(*v, event));
                let mut others = names.flatten().filter(|event| !is_one(event));
                others.any(|event| self.flow.passes(value, event) != Some(false))
            })
    }

    /// Whether the case can have reached the split after its last value, which stands at this
    /// place. Yes where nobody can tell.
    fn is_reached(&self, value_at: usize, value: &Event) -> bool {
        if self.is_open || self.flow.is_unknown(value) {
            return true;
        }
        let is_before = |place: usize, event: &Event| match (moment(event), moment(value)) {
            (Some(event), Some(value)) => event < value,
            _ => self.is_in_order && place < value_at,
        };
        let events = self.events.iter().enumerate();
        let later = events
            .filter(|(place, (_, event))| !is_before(*place, event))
            .map(|(_, (_, event))| *event);
        let done = later
            .chain(self.passed_over.iter().copied())
            .map(|event| event.activity.as_str())
            .collect();
        self.flow.is_reached(value, &done)
    }

    /// Whether the case went on where only the way of another outcome leads, the first time that
    /// it passed the split after a value. The next value is an event too.
    fn is_against(&self, after: &After<'_, '_>, label: &str) -> bool {
        let events: Vec<&Event> = std::iter::once(after.value)
            .chain(after.between.iter().map(|(_, event)| *event))
            .chain(after.next)
            .collect();
        let passes = self.passes_after(&events, 1, |_, _| true);
        let Some(first) = passes.first() else {
            return false;
        };
        let end = passes.get(1).copied().unwrap_or(events.len());
        let mut on_way = events.get(*first..end).unwrap_or_default().iter();
        on_way.any(|event| {
            self.is_inside(event, after)
                && self.flow.passes(after.value, event) == Some(true)
                && !self.flow.is_on_way(label, event)
        })
    }

    /// How often the events show for certain that the case passed the split. Events of one moment
    /// can have happened in another order.
    fn sure_passes(&self, events: &[&Event]) -> usize {
        let is_later = |earlier: Option<&Event>, event: &Event| {
            let Some(earlier) = earlier else {
                let tied = moment(event).and_then(|time| self.at.get(&time));
                let mut names = tied.into_iter().flat_map(BTreeMap::values).flatten();
                let is_known = |other: &Event| !self.flow.is_unknown(other);
                return !names.any(|other| other.activity != event.activity && is_known(other));
            };
            match (moment(earlier), moment(event)) {
                (Some(earlier), Some(event)) => earlier < event,
                _ => self.is_in_order,
            }
        };
        self.passes_after(events, 0, is_later).len()
    }

    /// The places of the events that show that the case passed the split once more, where the
    /// first `known` events came before. `is_later` says whether an event is later than the one
    /// that it is compared with, or than all others if there is none.
    fn passes_after(
        &self,
        events: &[&Event],
        known: usize,
        is_later: impl Fn(Option<&Event>, &Event) -> bool,
    ) -> Vec<usize> {
        let mut found = Vec::new();
        // The last event of each name since the last pass. An earlier one says nothing more
        let mut since: Vec<&Event> = Vec::new();
        for (place, event) in events.iter().enumerate() {
            if self.flow.is_unknown(event) {
                continue;
            }
            let is_later = |earlier: Option<&Event>| is_later(earlier, event);
            if place >= known
                && self
                    .flow
                    .is_new_pass(&since, event, |one| is_later(Some(one)))
                && (!since.is_empty() || is_later(None))
            {
                found.push(place);
                since.clear();
            }
            since.retain(|one| one.activity != event.activity);
            since.push(event);
        }
        found
    }
}
