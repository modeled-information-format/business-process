//! Which records of two definitions are probably the same under other names. This is only a hint for
//! the person who looks at them: it changes nothing else in the result.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::sides::{Matches, Side};
use super::{named, quoted, said};
use crate::Records;
use crate::readback::steps::Steps;
use crate::records::Record;

/// What all words in common count, one neighbor in common, and the same place in the process.
const WORDS: usize = 1000;
const NEIGHBOR: usize = 300;
const PLACE: usize = 200;
/// What the words and neighbors have to count together, so that a pair is suggested.
const LEAST: usize = 500;
/// Two words are the same if they begin with the same letters, so many of them.
const LETTERS: usize = 5;
/// How many common words the reason names.
const NAMED: usize = 5;

/// Two records that are probably the same, and what speaks for it.
#[derive(Debug)]
pub(super) struct Suggestion<'a> {
    pub(super) same: [&'a Record; 2],
    pub(super) why: String,
}

/// A record with what it is compared by.
struct Candidate<'a> {
    record: &'a Record,
    /// The start of each word, and the word.
    words: Vec<(String, String)>,
    /// Its place among the steps, from 0 to `PLACE`.
    place: Option<usize>,
}

pub(super) struct Suggesting<'a, 'c> {
    records: &'a Records,
    matches: &'c Matches<'a>,
    /// The steps of each side, if both have an order.
    steps: Option<[Steps<'a>; 2]>,
}

fn words(record: &Record) -> Vec<(String, String)> {
    let text = said(record).to_lowercase();
    let words = text.split(|sign: char| !sign.is_alphanumeric());
    let mut seen = BTreeSet::new();
    let words = words.filter(|word| !word.is_empty());
    let words = words.map(|word| {
        (
            word.chars().take(LETTERS).collect::<String>(),
            word.to_owned(),
        )
    });
    words
        .filter(|(start, _)| seen.insert(start.clone()))
        .collect()
}

impl<'a, 'c> Suggesting<'a, 'c> {
    pub(super) fn new(
        records: &'a Records,
        sides: [&Side<'a>; 2],
        matches: &'c Matches<'a>,
    ) -> Self {
        let has_order = sides.iter().all(|side| side.order.is_some());
        let steps = || sides.map(|side| Steps::new(records, side.definition));
        Self {
            records,
            matches,
            steps: has_order.then(steps),
        }
    }

    /// The likely pairs among records without a match, the most likely first. None is in two pairs.
    pub(super) fn pairs(&self, ours: &[&'a Record], theirs: &[&'a Record]) -> Vec<Suggestion<'a>> {
        let ours = self.candidates(ours, 0);
        let theirs = self.candidates(theirs, 1);
        let mut in_names: BTreeMap<&str, usize> = BTreeMap::new();
        for (start, _) in ours.iter().chain(&theirs).flat_map(|one| &one.words) {
            *in_names.entry(start).or_default() += 1;
        }
        // A word that many names have says little
        let weight = |start: &str| WORDS / in_names.get(start).copied().unwrap_or(1);
        let pairs = ours.iter().flat_map(|one| {
            let same = theirs.iter();
            let same = same.filter(|other| other.record.kind() == one.record.kind());
            same.map(move |other| (one, other))
        });
        let likely = pairs.filter_map(|(one, other)| {
            let near = self.near(one.record, other.record);
            let neighbors = near.iter().flatten().count();
            let likely = in_common([one, other], weight) + neighbors * NEIGHBOR;
            let apart = one.place.zip(other.place);
            let place = apart.map_or(0, |(one, other)| PLACE - one.abs_diff(other));
            (likely >= LEAST).then_some((Reverse(likely + place), one, other, near))
        });
        let mut all: Vec<_> = likely.collect();
        all.sort_by_key(|(likely, one, other, _)| {
            (*likely, one.record.name(), other.record.name())
        });
        let mut taken = BTreeSet::new();
        let mut found = Vec::new();
        for (_, one, other, near) in all {
            let paths = [one, other].map(|one| one.record.path.as_str());
            if paths.iter().all(|path| !taken.contains(path)) {
                taken.extend(paths);
                found.push(Suggestion {
                    same: [one.record, other.record],
                    why: why([one, other], near, weight),
                });
            }
        }
        found
    }

    fn candidates(&self, all: &[&'a Record], side: usize) -> Vec<Candidate<'a>> {
        let steps = self.steps.as_ref().and_then(|steps| steps.get(side));
        let place = |record: &Record| {
            let steps = steps?;
            Some(steps.number(record)? * PLACE / steps.all.len())
        };
        let all = all.iter().map(|record| Candidate {
            record,
            words: words(record),
            place: place(record),
        });
        all.collect()
    }

    /// The step straight before both, and the one straight after both, as far as it has a match.
    fn near(&self, ours: &Record, theirs: &Record) -> [Option<&'a Record>; 2] {
        let leads = |from: &Record, to: &Record| {
            let mut next = self.records.targets(from, "followed-by").into_iter();
            next.any(|next| next.path == to.path)
        };
        let find = |is_near: &dyn Fn(&Record, &Record) -> bool| {
            let mut both = self.matches.both.iter();
            let both = both.find(|m| is_near(m.ours, ours) && is_near(m.theirs, theirs));
            both.map(|m| m.ours)
        };
        [find(&leads), find(&|matched, one| leads(one, matched))]
    }
}

/// The words that both have, with those of the first.
fn common<'c>([one, other]: [&'c Candidate<'_>; 2]) -> impl Iterator<Item = &'c (String, String)> {
    let is_in_other = |(start, _): &&(String, String)| other.words.iter().any(|w| w.0 == *start);
    one.words.iter().filter(is_in_other)
}

/// How much of the words two have in common, from 0 to `WORDS`. It is the middle between the part of
/// all words and the part of the shorter name, because one source often says more than the other.
fn in_common(both: [&Candidate<'_>; 2], weight: impl Fn(&str) -> usize) -> usize {
    let all = both.map(|one| {
        one.words
            .iter()
            .map(|(start, _)| weight(start))
            .sum::<usize>()
    });
    let shared: usize = common(both).map(|(start, _)| weight(start)).sum();
    let part = |of: usize| (shared * WORDS).checked_div(of).unwrap_or(0);
    let [one, other] = all;
    (2 * part(one + other)).midpoint(part(one.min(other)))
}

fn why(
    both: [&Candidate<'_>; 2],
    [before, after]: [Option<&Record>; 2],
    weight: impl Fn(&str) -> usize,
) -> String {
    let near: Vec<String> = [("after", before), ("before", after)]
        .into_iter()
        .filter_map(|(word, step)| Some(format!("straight {word} {}", named(step?))))
        .collect();
    let mut why = Vec::new();
    if !near.is_empty() {
        why.push(format!("Both come {}.", near.join(" and ")));
    }
    let [_, other] = both;
    let mut words: Vec<&(String, String)> = common(both).collect();
    words.sort_by_key(|(start, _)| Reverse(weight(start)));
    words.truncate(NAMED);
    let words = words.iter().map(|(start, word)| {
        let mut theirs = other.words.iter().filter(|(other, _)| other == start);
        match theirs.next() {
            Some((_, other)) if other != word => format!("{} and {}", quoted(word), quoted(other)),
            _ => quoted(word),
        }
    });
    let words: Vec<String> = words.collect();
    if !words.is_empty() {
        let words = words.join(", ");
        why.push(format!("Words that are the same or begin alike: {words}."));
    }
    why.join(" ")
}
