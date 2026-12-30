//! What supports each element, and how strong that support is.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::Records;
use crate::records::{Record, without_blanks};
use crate::rules::{has, shown};

/// The types that need evidence once they are past draft.
const NEEDS_EVIDENCE: [&str; 6] = [
    "process-activity",
    "decision-point",
    "process-event",
    "process-exception",
    "process-definition",
    "process-rule",
];

/// How strong the evidence of one element is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strength {
    /// The `entity_id` of the element, or another name that no other record has.
    pub element: String,
    /// The level that the record states, or `nothing`.
    pub level: String,
    /// How many separate sources its evidence comes from.
    pub sources: usize,
}

/// The strength of the evidence for each element, in the order of the files.
///
/// The level is as the record states it. The sources are counted: passages from one source count once, and so does a
/// run with the log that it was taken from.
pub fn evidence_strength(records: &Records) -> Vec<Strength> {
    let elements = records
        .iter()
        .filter(|r| NEEDS_EVIDENCE.contains(&r.kind()));
    let strength = |record| Strength {
        element: records.label(record).to_owned(),
        level: shown(&record.entity()["evidence_level"]),
        sources: sources(records, record),
    };
    elements.map(strength).collect()
}

/// How many separate sources the evidence of a record comes from.
pub(crate) fn sources(records: &Records, record: &Record) -> usize {
    let source = |item: &Record| {
        let named = match item.kind() {
            "evidence-item" => item.text("source_ref"),
            "process-run" => item.text("log_ref"),
            _ => return None,
        };
        let named = without_blanks(named);
        let unnamed = named.is_empty();
        Some(if unnamed {
            item.address()
        } else {
            named.to_owned()
        })
    };
    let behind = records.targets(record, "evidenced-by").into_iter();
    behind.filter_map(source).collect::<BTreeSet<_>>().len()
}

/// What is wrong with the evidence of one record.
pub(crate) fn evidence(records: &Records, record: &Record) -> Vec<String> {
    let mut found = Vec::new();
    let past_draft = !matches!(record.text("status"), "draft" | "proposed");
    if NEEDS_EVIDENCE.contains(&record.kind()) && past_draft {
        if !has(records, record, "evidenced-by") {
            found.push("is past draft but has no evidenced-by link".to_owned());
        }
        if record.entity()["evidence_level"] == Value::Null {
            found.push("is past draft but has no evidence_level".to_owned());
        }
    }
    let (wrong, roles) = confirmations(records, record);
    found.extend(wrong);
    let behind = records.targets(record, "evidenced-by");
    let missing = match record.text("evidence_level") {
        "observed-in-practice" if !behind.iter().any(|e| is_observation(e)) => {
            "links to no run, log or observation"
        },
        "quote-verified" if !behind.iter().any(|e| has_quote(e)) => {
            "links to no evidence with an exact_quote"
        },
        "confirmed-by-one-person" if roles == 0 => "has no confirmation by a role of the set",
        "confirmed-by-two-roles" if roles < 2 => {
            "has no confirmations by two different roles of the set"
        },
        _ => return found,
    };
    found.push(format!(
        "is {} but {missing}",
        record.text("evidence_level")
    ));
    found
}

/// What is wrong with the confirmations of a record, and how many different roles gave the others.
fn confirmations(records: &Records, record: &Record) -> (Vec<String>, usize) {
    let named = record.list("confirmations").iter();
    let named: BTreeSet<String> = named.map(|one| shown(&one["role_id"])).collect();
    let wrong = |id: &String| match records.by_id_or_role(id) {
        None => Some(format!(
            "is confirmed by role {id}, which is not in the set"
        )),
        Some(role) if role.kind() != "role" => {
            Some(format!("is confirmed by {id}, which is no role"))
        },
        Some(_) => None,
    };
    let lines: Vec<String> = named.iter().filter_map(wrong).collect();
    let roles = named.len() - lines.len();
    (lines, roles)
}

fn has_quote(evidence: &Record) -> bool {
    !without_blanks(evidence.text("exact_quote")).is_empty()
}

/// Whether the evidence shows what happened, and not what someone said or wrote.
fn is_observation(evidence: &Record) -> bool {
    let kind = evidence.text("source_kind");
    evidence.kind() == "process-run"
        || matches!(
            kind,
            "in-person-observation" | "event-log" | "desktop-observation"
        )
}
