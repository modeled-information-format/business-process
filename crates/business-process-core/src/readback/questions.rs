//! What the records leave open, as questions to the people who do the work.

use super::ReadBack;
use super::steps::after;
use super::told::{Told, has_condition};
use super::words::{line, mark, name, question, row, sentence, texts, title};
use crate::records::Record;

impl ReadBack<'_> {
    pub(super) fn questions(&self) -> Vec<Told> {
        let steps = self.steps.all.iter().map(|one| (one, self.about_step(one)));
        let ends = self.steps.ends.iter().map(|one| (one, self.about_end(one)));
        let exceptions = self.exceptions.iter();
        let exceptions = exceptions.map(|(one, _)| (one, self.about_exception(one)));
        let all = steps.chain(ends).chain(exceptions);
        let all = all.flat_map(|(one, asked)| {
            let asked = asked.into_iter();
            asked.map(|text| Told::new(format!("{text} {}", mark(one))))
        });
        all.chain(self.disagreements()).collect()
    }

    fn about_step(&self, step: &Record) -> Vec<String> {
        let title = question(&title(step));
        let mut all = Vec::new();
        if step.kind() == "process-activity" {
            if self.names(step, "activity-performed-by").is_empty() {
                all.push(format!("Who does this: {title}"));
            }
            if step.text("activity_type") == "not-stated" {
                all.push(format!("How is this done: {title}"));
            }
            let open = texts(step.list("known_ambiguities"));
            let open = open.iter().map(|open| question(open));
            all.extend(open.map(|open| format!("What does this mean: {open}")));
        }
        let needs_judgment = step.entity()["judgment_needed"] == true;
        if needs_judgment && self.names(step, "decided-by").is_empty() {
            all.push(format!("Who decides this: {title}"));
        }
        let is_choice = !needs_judgment && step.text("gateway_kind") != "parallel";
        let open = step.list("outcomes").iter();
        for outcome in open.filter(|outcome| is_choice && !has_condition(outcome)) {
            let label = line(outcome["label"].as_str().unwrap_or_default());
            all.push(format!("When is \"{label}\" the answer to this: {title}"));
        }
        let next = after(self.records, step);
        if next.is_empty() && self.is_ordered() {
            all.push(format!("What comes after this: {title}"));
        }
        if next.len() > 1 && step.kind() != "decision-point" {
            let next = next.iter().map(|next| format!("\"{}\"", name(next)));
            let next = row(&next.collect::<Vec<_>>(), "and");
            let asked = "Do all of these come, or only one:";
            all.push(format!(
                "{asked} {next}? They follow this: {}",
                sentence(&name(step))
            ));
        }
        all
    }

    /// An end that no step leads to, although the steps have an order.
    fn about_end(&self, end: &Record) -> Vec<String> {
        let next = self.steps.all.iter();
        let mut next = next.flat_map(|step| after(self.records, step));
        if !self.is_ordered() || next.any(|next| next.path == end.path) {
            return Vec::new();
        }
        let title = question(&name(end));
        vec![format!("What leads to this end: {title}")]
    }

    fn about_exception(&self, exception: &Record) -> Vec<String> {
        let title = question(&name(exception));
        let by = self.records.targets(exception, "handled-by-activity");
        let mut all = Vec::new();
        if by.is_empty() && exception.text("handling").trim().is_empty() {
            all.push(format!("What do you do when this happens: {title}"));
        }
        if exception.text("sanctioned") == "unknown" {
            all.push(format!(
                "Does the owner of the process accept this: {title}"
            ));
        }
        all
    }

    /// The open disagreements about the process, a part of it, or one of its rules.
    fn disagreements(&self) -> impl Iterator<Item = Told> {
        let is_open = |one: &&Record| {
            let mut about = self.records.targets(one, "disputes").into_iter();
            one.kind() == "source-disagreement"
                && one.text("resolution_state") == "open"
                && about.any(|about| self.has(about))
        };
        let mut open: Vec<&Record> = self.records.iter().filter(is_open).collect();
        open.sort_by_key(|one| one.name());
        open.into_iter().map(|one| {
            let title = question(&name(one));
            let mut told = Told::new(format!("{title} {} Our sources do not agree:", mark(one)));
            for claim in one.list("claims") {
                let said = sentence(claim["claim"].as_str().unwrap_or_default());
                let from = claim["evidence_id"].as_str().unwrap_or_default();
                told.add(format!("{said} ({from})"));
            }
            told
        })
    }
}
