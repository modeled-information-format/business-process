//! What the records leave open, as questions to the people who do the work.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use super::ReadBack;
use super::steps::after;
use super::told::{Told, has_condition};
use super::words::{line, mark, name, question, row, sentence, spans, texts, title};
use crate::records::Record;

/// One thing that the records leave open about one of them.
struct Open<'a> {
    about: &'a Record,
    /// The question if nothing else is open in the same way.
    alone: String,
    /// The question about several records.
    several: String,
    /// The line of this record below the question about several. Without it, the question names the
    /// steps by their numbers.
    here: Option<String>,
}

/// A question, with what decides its place.
struct Asked<'a> {
    told: Told,
    about: Vec<&'a Record>,
}

impl<'a> Open<'a> {
    fn new(about: &'a Record, alone: &str, several: &str) -> Self {
        let title = title(about);
        Self {
            about,
            alone: format!("{alone} {} {}", question(&title), mark(about)),
            several: several.to_owned(),
            here: Some(format!("{} {}", sentence(&title), mark(about))),
        }
    }

    /// Something in a record that a person has to say in clear words.
    fn unclear(about: &'a Record, text: &str) -> Self {
        let text = text.trim_end_matches('.');
        let mark_after = if text.ends_with('?') { "" } else { "?" };
        let asked = format!("Can you make this clear: \"{text}\"{mark_after}");
        Self {
            about,
            alone: format!("{asked} {}", mark(about)),
            several: asked,
            here: None,
        }
    }
}

impl<'a> ReadBack<'a> {
    /// The questions, that about the most records first.
    pub(super) fn questions(&self) -> Vec<Told> {
        let steps = self.steps.all.iter().flat_map(|one| self.about_step(one));
        let ends = self.steps.ends.iter().filter_map(|one| self.about_end(one));
        let exceptions = self.exceptions.iter();
        let exceptions = exceptions.flat_map(|(one, _)| about_exception(self, one));
        let mut asked = self.joined(steps.chain(ends).chain(exceptions));
        asked.extend(self.disagreements());
        asked.sort_by_cached_key(|one| {
            let depending = self.depending(&one.about);
            Reverse((one.about.len(), depending))
        });
        asked.into_iter().map(|one| one.told).collect()
    }

    /// Asks what is open for several records in the same way only once.
    fn joined(&self, all: impl Iterator<Item = Open<'a>>) -> Vec<Asked<'a>> {
        let mut groups: Vec<Vec<Open<'a>>> = Vec::new();
        for one in all {
            let mut known = groups.iter_mut();
            let is_same = |group: &&mut Vec<Open<'a>>| {
                let mut group = group.iter();
                group.any(|other| other.several == one.several)
            };
            match known.find(is_same) {
                Some(group) => group.push(one),
                None => groups.push(vec![one]),
            }
        }
        groups.iter().map(|group| self.group(group)).collect()
    }

    fn group(&self, group: &[Open<'a>]) -> Asked<'a> {
        let mut about: Vec<&Record> = group.iter().map(|one| one.about).collect();
        about.dedup_by_key(|one| one.path.as_str());
        let told = match group {
            [one] => Told::new(&*one.alone),
            [first, ..] if first.here.is_none() => {
                let numbers = about.iter().filter_map(|one| self.steps.number(one));
                let (word, numbers) = spans(numbers.collect());
                Told::new(format!("{} It is about {word} {numbers}.", first.several))
            },
            _ => {
                let more = group.iter().filter_map(|one| one.here.as_deref());
                Told {
                    text: group.first().map_or("", |one| &one.several).to_owned(),
                    more: more.map(Told::new).collect(),
                }
            },
        };
        Asked { told, about }
    }

    /// How many steps these records are about, or lead to.
    fn depending(&self, about: &[&Record]) -> usize {
        let from: Vec<&Record> = about.iter().flat_map(|one| self.places(one)).collect();
        let all = self.steps.all.iter();
        all.filter(|step| from.iter().any(|from| self.steps.leads(from, step)))
            .count()
    }

    /// The steps that a record is about.
    fn places(&self, record: &Record) -> Vec<&'a Record> {
        let of = self.exceptions.iter();
        let mut of = of.filter(|(one, _)| one.path == record.path);
        let about: Vec<&str> = if record.kind() == "process-rule" {
            let governed = self.governed(record).into_iter();
            governed.map(|one| one.path.as_str()).collect()
        } else {
            of.next()
                .map_or_else(|| vec![record.path.as_str()], |(_, of)| of.clone())
        };
        let is_whole = about.contains(&self.definition.path.as_str());
        let steps = self.steps.all.iter().copied();
        steps
            .filter(|step| is_whole || about.contains(&step.path.as_str()))
            .collect()
    }

    fn about_step(&self, step: &'a Record) -> Vec<Open<'a>> {
        let mut all = Vec::new();
        if step.kind() == "process-activity" {
            if self.names(step, "activity-performed-by").is_empty() {
                all.push(Open::new(step, "Who does this:", "Who does each of these?"));
            }
            if step.text("activity_type") == "not-stated" {
                let several = "How is each of these done?";
                all.push(Open::new(step, "How is this done:", several));
            }
            let open = texts(step.list("known_ambiguities"));
            all.extend(open.iter().map(|open| Open::unclear(step, open)));
        }
        let needs_judgment = step.entity()["judgment_needed"] == true;
        if needs_judgment && self.names(step, "decided-by").is_empty() {
            let several = "Who decides each of these?";
            all.push(Open::new(step, "Who decides this:", several));
        }
        let is_choice = !needs_judgment && step.text("gateway_kind") != "parallel";
        let open = step.list("outcomes").iter();
        for outcome in open.filter(|outcome| is_choice && !has_condition(outcome)) {
            let label = line(outcome["label"].as_str().unwrap_or_default());
            let alone = format!("When is \"{label}\" the answer to this:");
            let mut open = Open::new(step, &alone, "When is each of these the answer?");
            open.here = (open.here).map(|title| format!("\"{label}\" to this: {title}"));
            all.push(open);
        }
        let next = after(self.records, step);
        if next.is_empty() && self.is_ordered() {
            let several = "What comes after each of these?";
            all.push(Open::new(step, "What comes after this:", several));
        }
        if next.len() > 1 && step.kind() != "decision-point" {
            let next = next.iter().map(|next| format!("\"{}\"", name(next)));
            let next = row(&next.collect::<Vec<_>>(), "and");
            let title = format!("{} {}", sentence(&name(step)), mark(step));
            all.push(Open {
                about: step,
                alone: format!(
                    "Do all of these come, or only one: {next}? They follow this: {title}"
                ),
                several: "Do all of the next steps come, or only one?".to_owned(),
                here: Some(format!("{title} It leads to {next}.")),
            });
        }
        all
    }

    /// An end that no step leads to, although the steps have an order.
    fn about_end(&self, end: &'a Record) -> Option<Open<'a>> {
        let next = self.steps.all.iter();
        let mut next = next.flat_map(|step| after(self.records, step));
        let is_open = self.is_ordered() && !next.any(|next| next.path == end.path);
        let several = "What leads to each of these ends?";
        is_open.then(|| Open::new(end, "What leads to this end:", several))
    }

    /// The open disagreements about the process, a part of it, or one of its rules.
    fn disagreements(&self) -> impl Iterator<Item = Asked<'a>> {
        let about = |one: &Record| {
            let mut about = self.records.targets(one, "disputes");
            let mut seen = BTreeSet::new();
            about.retain(|about| self.has(about) && seen.insert(about.path.as_str()));
            about
        };
        let is_open = |one: &&Record| {
            one.kind() == "source-disagreement"
                && one.text("resolution_state") == "open"
                && !about(one).is_empty()
        };
        let mut open: Vec<&Record> = self.records.iter().filter(is_open).collect();
        open.sort_by_key(|one| one.name());
        open.into_iter().map(move |one| {
            let title = question(&name(one));
            let mut told = Told::new(format!("{title} {} Our sources do not agree:", mark(one)));
            for claim in one.list("claims") {
                let said = sentence(claim["claim"].as_str().unwrap_or_default());
                let from = claim["evidence_id"].as_str().unwrap_or_default();
                told.add(format!("{said} ({from})"));
            }
            let about = about(one);
            Asked { told, about }
        })
    }
}

fn about_exception<'a>(told: &ReadBack<'a>, exception: &'a Record) -> Vec<Open<'a>> {
    let by = told.records.targets(exception, "handled-by-activity");
    let mut all = Vec::new();
    if by.is_empty() && exception.text("handling").trim().is_empty() {
        let several = "What do you do when each of these happens?";
        let alone = "What do you do when this happens:";
        all.push(Open::new(exception, alone, several));
    }
    if exception.text("sanctioned") == "unknown" {
        let several = "Does the owner of the process accept each of these?";
        let alone = "Does the owner of the process accept this:";
        all.push(Open::new(exception, alone, several));
    }
    all
}
