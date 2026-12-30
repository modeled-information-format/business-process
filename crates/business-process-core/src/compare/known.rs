//! Differences that a record of the folder holds already.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::sides::source;
use super::{Difference, by_name, is_run};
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
}

/// The record that holds a difference: of the same kind, about its elements, from one of its sources.
pub(super) fn find<'a>(records: &'a Records, one: &Difference<'a>) -> Option<Known<'a>> {
    let sources: BTreeSet<String> = one.evidence().into_iter().map(source).collect();
    let holds = |record: &&'a Record| {
        let disputed = records.targets(record, "disputes");
        let is_disputed = |element: &&Record| disputed.iter().any(|d| d.path == element.path);
        let mut evidence = evidence(records, record).into_iter();
        record.kind() == "source-disagreement"
            && record.text("disagreement_kind") == one.kind
            && one.about().iter().all(is_disputed)
            && evidence.any(|behind| sources.contains(&source(behind)))
    };
    let record = *by_name(records.iter().filter(holds)).first()?;
    let evidence = evidence(records, record);
    let is_new = |one: &&Record| !evidence.iter().any(|known| known.path == one.path);
    let claimed = || one.claims().map(|claim| claim.evidence);
    let day = |text: &str| text.get(..10).unwrap_or_default().to_owned();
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
    let is_open = record.text("resolution_state") == "open";
    let runs = claimed().filter(|one| is_run(one) && !is_open);
    Some(Known {
        kind: one.kind,
        elements: one.elements(),
        record,
        new_evidence: by_name(claimed().filter(is_new)),
        newer_runs: by_name(runs.filter(is_newer)),
    })
}

/// The evidence that a disagreement names, in its claims or by a link.
fn evidence<'a>(records: &'a Records, record: &Record) -> Vec<&'a Record> {
    let claims = record.list("claims").iter();
    let named = claims.filter_map(|claim| records.by_id(claim["evidence_id"].as_str()?));
    let linked = records.targets(record, "evidenced-by");
    named.chain(linked).collect()
}

impl Known<'_> {
    /// Whether it is no news: it was not settled, or no newer run shows it.
    pub(super) const fn is_quiet(&self) -> bool {
        self.newer_runs.is_empty()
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
