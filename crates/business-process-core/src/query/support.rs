//! Which evidence supports a record.

use serde_json::{Value, json};

use super::map::{Map, Place};
use super::ways::join;
use crate::evidence::sources;
use crate::records::Record;

/// What an answer says of a piece of evidence: its place in the source, and its words.
const TOLD: [&str; 20] = [
    "name",
    "source_kind",
    "source_ref",
    "source_version",
    "source_digest",
    "locator",
    "exact_quote",
    "informant_role",
    "captured_on",
    "extraction_method",
    "checked_by_role",
    "run_scope",
    "case_count",
    "started",
    "ended",
    "run_outcome",
    "log_ref",
    "log_digest",
    "definition_version",
    "discovery_settings",
];

/// The evidence behind a record: how strong it is, the items, what was counted, and who disagrees.
pub(super) fn support(map: &Map<'_>, place: Place) -> Value {
    let mut told = json!({"element": map.label(place)});
    let Some(record) = map.record(place) else {
        return told;
    };
    for name in ["status", "evidence_level"] {
        if !record.text(name).is_empty() {
            told[name] = json!(record.text(name));
        }
    }
    told["sources"] = json!(sources(map.records, record));
    let mut evidence = map.to(place, "evidenced-by");
    evidence.sort_by_key(|one| map.label(*one));
    told["evidence"] = json!(map.labels(&evidence));
    let counts = counts(map, record);
    if !counts.is_empty() {
        told["counts"] = json!(counts);
    }
    if !record.list("confirmations").is_empty() {
        told["confirmations"] = json!(record.list("confirmations"));
    }
    let disputes = map.disputes(place);
    if !disputes.is_empty() {
        told["disagreements"] = json!(map.labels(&disputes));
    }
    told
}

/// The lists of a run that count something, each with the field that names what it counts.
const COUNTS: [(&str, &str); 3] = [
    ("activity_counts", "activity_id"),
    ("decision_counts", "decision_id"),
    ("skipped_counts", "activity_id"),
];

/// What the summaries of runs say about a step, whether or not its record names them as evidence.
fn counts(map: &Map<'_>, record: &Record) -> Vec<Value> {
    let runs = map.iter().filter(|(_, one)| one.kind() == "process-run");
    let runs = runs.flat_map(|(place, run)| COUNTS.map(|(list, id)| (place, run.list(list), id)));
    let all = runs.flat_map(|(place, list, id)| list.iter().map(move |one| (place, one, id)));
    let mine = all.filter(|(_, one, id)| one[*id].as_str() == Some(record.name()));
    mine.map(|(place, one, _)| {
        let mut told = json!({"run": map.label(place)});
        join(&mut told, one.clone());
        told
    })
    .collect()
}

/// One piece of evidence, or a disagreement with its claims.
pub(super) fn item(map: &Map<'_>, place: Place) -> Value {
    let mut told = json!({});
    let Some(record) = map.record(place) else {
        return told;
    };
    let entity = record.entity();
    for name in TOLD {
        if !entity[name].is_null() {
            told[name] = entity[name].clone();
        }
    }
    for name in ["claims", "disagreement_kind", "resolution_state"] {
        if !entity[name].is_null() {
            told[name] = entity[name].clone();
        }
    }
    told["file"] = json!(record.path);
    told
}
