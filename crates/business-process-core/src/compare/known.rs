//! Differences that a record of the folder holds already.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::sides::source;
use super::{Difference, Open, by_name, is_run, plain};
use crate::Records;
use crate::records::Record;

/// A difference that is recorded.
#[derive(Debug)]
pub(super) struct Known<'a> {
    kind: &'static str,
    elements: Vec<&'a Record>,
    record: &'a Record,
    new_evidence: Vec<&'a Record>,
    newer_runs: Vec<&'a Record>,
    /// Whether another definition shows it that the record does not name.
    has_new_source: bool,
    /// Where nothing but the kind, the elements and a source say that the record holds it: its
    /// question.
    guess: Option<String>,
}

/// The record that holds a difference. One that this command made has the `address` that it gives to
/// the difference, or if another definition was the first then, its question. Another one is of the same kind, about its elements, from one of its sources.
pub(super) fn find<'a>(
    records: &'a Records,
    one: &Difference<'a>,
    address: &str,
) -> Option<Known<'a>> {
    let sources: BTreeSet<String> = one.evidence().into_iter().map(source).collect();
    // What an automation did is no matter of the sources of its work, even if they are in dispute
    let mut runs = one
        .they_say
        .iter()
        .map(|(run, _)| run.text("automation_id"));
    let automation = runs.find(|id| !id.is_empty());
    let may_hold = |record: &Record| {
        let disputed = records.targets(record, "disputes");
        let is_disputed = |element: &&Record| disputed.iter().any(|d| d.path == element.path);
        let mut evidence = evidence(records, record).into_iter();
        // An extra element may have come up in more sources since then
        let is_about = if one.ours.is_empty() {
            one.theirs.iter().any(is_disputed)
        } else {
            one.ours.iter().all(is_disputed)
        };
        // One that this command made holds only its own question
        let is_asked = !record.agent().starts_with("business-process ")
            || plain(record.text("name")) == plain(&one.name);
        is_asked
            && record.text("disagreement_kind") == one.kind
            && is_about
            && evidence.any(|behind| {
                automation.map_or_else(
                    || sources.contains(&source(behind)),
                    |id| behind.text("automation_id") == id,
                )
            })
    };
    let is_made = |record: &Record| record.address() == address;
    let day = |text: &str| text.get(..10).unwrap_or_default().to_owned();
    let is_open = |record: &Record| record.text("resolution_state") == "open";
    let holds = records.iter().filter(|record| {
        record.kind() == "source-disagreement" && (is_made(record) || may_hold(record))
    });
    let record = holds.min_by_key(|record| {
        let settled = Reverse(day(record.text("resolved_on")));
        (!is_made(record), !is_open(record), settled, record.name())
    })?;
    let evidence = evidence(records, record);
    let known: BTreeSet<String> = evidence.iter().map(|one| source(one)).collect();
    let is_new = |one: &&Record| !evidence.iter().any(|known| known.path == one.path);
    let claimed = || one.claims().map(|claim| claim.evidence);
    let settled = day(record.text("resolved_on"));
    let is_newer = |run: &&'a Record| {
        let ended = day(run.text("ended"));
        // Without one of the two days, a run that the record does not name may be a newer one
        if settled.is_empty() || ended.is_empty() {
            is_new(run)
        } else {
            ended > settled
        }
    };
    let runs = claimed().filter(|one| is_run(one) && !is_open(record));
    let others = one.they_say.iter().filter(|(source, _)| !is_run(source));
    let mut others = others.flat_map(|(_, said)| &said.claims);
    Some(Known {
        kind: one.kind,
        elements: one.elements(),
        record,
        new_evidence: by_name(claimed().filter(is_new)),
        newer_runs: by_name(runs.filter(is_newer)),
        has_new_source: others.any(|one| !known.contains(&source(one.evidence))),
        guess: (!is_made(record)).then(|| one.name.clone()),
    })
}

/// The records that a person made and that fit several differences. Each may hold only one of them.
pub(super) fn unclear<'a>(known: &[Known<'a>]) -> Vec<Open<'a>> {
    let mut groups: BTreeMap<_, Vec<(&Known<'a>, &str)>> = BTreeMap::new();
    for one in known {
        if let Some(name) = &one.guess {
            let key = one.record.path.as_str();
            groups.entry(key).or_default().push((one, name));
        }
    }
    let several = groups.into_values().filter(|group| group.len() > 1);
    let several = several.map(|group| {
        let record = group.first().map_or("", |(one, _)| one.record.name());
        let names: Vec<&str> = group.iter().map(|(_, name)| *name).collect();
        let elements = group.iter().flat_map(|(one, _)| &one.elements);
        Open {
            elements: by_name(elements.copied()),
            why: format!("{record} may hold only one of these: {}", names.join(" ")),
            ..Open::default()
        }
    });
    several.collect()
}

/// The evidence that a disagreement names, in its claims or by a link.
fn evidence<'a>(records: &'a Records, record: &Record) -> Vec<&'a Record> {
    let claims = record.list("claims").iter();
    let named = claims.filter_map(|claim| records.by_id(claim["evidence_id"].as_str()?));
    let linked = records.targets(record, "evidenced-by");
    named.chain(linked).collect()
}

impl Known<'_> {
    /// Whether it is no news: no other definition shows it, and if it was settled, no newer run.
    pub(super) const fn is_quiet(&self) -> bool {
        self.newer_runs.is_empty() && !self.has_new_source
    }

    pub(super) fn to_json(&self) -> Value {
        let ids = |of: &[&Record]| of.iter().map(|one| one.name()).collect::<Value>();
        json!({
            "kind": self.kind,
            "elements": ids(&self.elements),
            "record": self.record.name(),
            "state": self.record.text("resolution_state"),
            "new_evidence": ids(&self.new_evidence),
            "newer_runs": ids(&self.newer_runs),
        })
    }
}
