//! The short form of the text: the way through the process, and what to ask first.

use super::told::Told;
use super::words::{mark, name, row, sentence, shown, spans, title};
use super::{ReadBack, list};
use crate::records::Record;

/// How many steps are named one by one, and how many lines tell the others.
const STEPS: usize = 15;
/// How many questions the short form asks.
const QUESTIONS: usize = 10;
/// How many lines a question has below it.
const LINES: usize = 5;

/// Steps in a row that the same people or systems do.
struct Stretch<'a> {
    /// Nobody, if the row holds only events and decisions so far.
    by: Option<String>,
    steps: Vec<&'a Record>,
}

/// So many of these, as a person writes it.
fn count(number: usize, one: &str) -> String {
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {one}{more}")
}

/// The first lines, and how many there are more.
fn cut(all: &mut Vec<Told>, most: usize) {
    if let Some(more) = all.len().checked_sub(most).filter(|more| *more > 0) {
        all.truncate(most);
        all.push(Told::new(format!("And {more} more.")));
    }
}

impl<'a> ReadBack<'a> {
    pub(super) fn short(&self) -> String {
        let mut questions = self.questions();
        let left = questions.len().saturating_sub(QUESTIONS);
        questions.truncate(QUESTIONS);
        for question in &mut questions {
            cut(&mut question.more, LINES);
        }
        let mut about: Vec<Told> = self.about().filter(|one| one.more.is_empty()).collect();
        about.push(Told::new(format!(
            "Our records have {}, {} and {} for this process. The full text tells each of them.",
            count(self.steps.all.len(), "step"),
            count(self.exceptions.len(), "exception"),
            count(self.rules.len(), "rule"),
        )));
        let title = shown(&name(self.definition));
        let follow = self.follow();
        let mut text = format!(
            "# {title}\n\nThis is the short form of what our records say about this work. {follow}Please tell us what is wrong and what is missing, and answer the questions. The letters and numbers in brackets say which record a line comes from.\n\n{}",
            list(about)
        );
        if !self.steps.all.is_empty() {
            text.push_str("\n## The way through\n\n");
            text.push_str(&self.way_through());
        }
        if !questions.is_empty() {
            text.push_str("\n## What we need to know first\n\n");
            text.push_str(&list(questions));
        }
        if left == 0 {
            return text;
        }
        let more = count(left, "more question");
        format!("{text}\nThe full text has {more}.\n")
    }

    fn way_through(&self) -> String {
        if self.steps.all.len() <= STEPS {
            let steps = self.steps.all.iter().zip(1..);
            return steps.fold(String::new(), |mut text, (step, number)| {
                let told = Told::new(self.one_line(step));
                told.write(&format!("{number}. "), 0, &mut text);
                text
            });
        }
        let stretches = self.stretches().into_iter();
        let mut lines = stretches
            .map(|one| self.stretch(&one))
            .collect::<Vec<Told>>();
        cut(&mut lines, STEPS);
        list(lines)
    }

    /// Those that do an activity or take a decision.
    fn people(&self, step: &Record) -> Vec<String> {
        let link = match step.kind() {
            "process-activity" => "activity-performed-by",
            "decision-point" => "decided-by",
            _ => return Vec::new(),
        };
        self.names(step, link)
    }

    fn one_line(&self, step: &Record) -> String {
        let words = match step.kind() {
            "decision-point" => ["decides", "decide"],
            _ => ["does", "do"],
        };
        let by = match self.people(step).as_slice() {
            [] => String::new(),
            [one] => format!(" {one} {} this.", words[0]),
            all => format!(" {} {} this.", row(all, "and"), words[1]),
        };
        format!("{}{by}", Self::heading(step))
    }

    fn stretches(&self) -> Vec<Stretch<'a>> {
        let mut all: Vec<Stretch<'a>> = Vec::new();
        for step in self.steps.all.iter().copied() {
            let by = match self.people(step).as_slice() {
                [] if step.kind() == "process-activity" => Some("nobody that we know".to_owned()),
                [] => None,
                people => Some(row(people, "and")),
            };
            match all.last_mut() {
                Some(last) if by.is_none() || last.by.is_none() || last.by == by => {
                    last.by = last.by.take().or(by);
                    last.steps.push(step);
                },
                _ => all.push(Stretch {
                    by,
                    steps: vec![step],
                }),
            }
        }
        all
    }

    fn stretch(&self, all: &Stretch<'a>) -> Told {
        let numbers = all.steps.iter().filter_map(|step| self.steps.number(step));
        let (word, numbers) = spans(numbers.collect());
        let by = all.by.as_ref();
        let by = by.map(|by| format!(", by {by}")).unwrap_or_default();
        let names: Vec<String> = all.steps.iter().map(|step| quoted(step)).collect();
        let names = match names.as_slice() {
            [first, _, .., last] => format!("from {first} to {last}"),
            few => row(few, "and"),
        };
        let word = if word == "step" { "Step" } else { "Steps" };
        Told::new(format!("{word} {numbers}{by}: {names}."))
    }

    /// The first line about a step.
    pub(super) fn heading(step: &Record) -> String {
        let before = match (step.kind(), step.text("event_position")) {
            ("process-event", "start") => "It starts with this: ",
            ("process-event", _) => "This happens: ",
            _ => "",
        };
        format!("{before}{} {}", sentence(&title(step)), mark(step))
    }
}

fn quoted(step: &Record) -> String {
    format!("\"{}\"", title(step))
}
