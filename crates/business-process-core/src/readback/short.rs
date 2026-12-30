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

impl<'a> ReadBack<'a> {
    pub(super) fn short(&self) -> String {
        let mut questions = self.questions();
        let left = questions.len().saturating_sub(QUESTIONS);
        questions.truncate(QUESTIONS);
        for question in &mut questions {
            let more = question.more.len().saturating_sub(LINES);
            question.more.truncate(LINES);
            if more > 0 {
                question.add(format!("And {more} more."));
            }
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
        let answer = if questions.is_empty() {
            "what is wrong and what is missing"
        } else {
            "what is wrong and what is missing, and answer the questions"
        };
        let mut text = format!(
            "# {title}\n\nThis is the short form of what our records say about this work. {follow}Please tell us {answer}. The letters and numbers in brackets say which record a line comes from.\n\n{}",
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
        let stretches = self.stretches();
        let (first, others) = stretches.split_at(STEPS.min(stretches.len()));
        let mut lines: Vec<Told> = first.iter().map(|one| self.stretch(one)).collect();
        let left: usize = others.iter().map(|one| one.steps.len()).sum();
        if left > 0 {
            lines.push(Told::new(format!("And {}.", count(left, "more step"))));
        }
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
            [] if step.kind() == "process-activity" => " We do not know who does this.".to_owned(),
            [] => String::new(),
            [one] => format!(" {one} {} this.", words[0]),
            all => format!(" {} {} this.", row(all, "and"), words[1]),
        };
        let retired = if is_retired(step) {
            " The record of this step is retired."
        } else {
            ""
        };
        format!("{}{by}{retired}", Self::heading(step))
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
        let retired = all.steps.iter().filter(|step| is_retired(step));
        let retired = spans(retired.filter_map(|step| self.steps.number(step)).collect());
        let retired = match retired {
            (_, numbers) if numbers.is_empty() => String::new(),
            ("step", number) => format!(" The record of step {number} is retired."),
            (_, numbers) => format!(" The records of steps {numbers} are retired."),
        };
        Told::new(format!("{word} {numbers}{by}: {names}.{retired}"))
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

fn is_retired(step: &Record) -> bool {
    step.text("status") == "retired"
}

fn quoted(step: &Record) -> String {
    format!("\"{}\"", title(step))
}
