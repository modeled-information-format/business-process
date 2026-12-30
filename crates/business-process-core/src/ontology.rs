//! The check of each record against the ontology that it names. The rules are those of MIF, in the
//! crates `mif-ontology` and `mif-resolve`. Here is only what a process asks beyond them.

use std::path::Path;

use mif_ontology::{OntologyCheck, ProblemCode};
use mif_resolve::{CheckFinding, RecordSetCheck};
use serde_json::Value;

use crate::records::Record;
use crate::rules::shown;
use crate::{CheckError, Records, check_processes};

/// Every problem in the records, each with the file or the ontology that it is in.
///
/// The records are checked against the ontologies in the folder `ontologies`, and as a process.
/// Everything counts, also what is only a warning in MIF.
///
/// # Errors
///
/// Fails if an ontology, or the configuration of a bundle, cannot be used.
pub fn check_records(records: &Records, ontologies: &Path) -> Result<Vec<String>, CheckError> {
    let check = OntologyCheck::load(ontologies)?;
    let mut set = RecordSetCheck::new(check, true, |file| Ok(jsonld(file)?.ok()));
    set.give(&[records.folder().to_path_buf()]);
    let mut found = Vec::new();
    for record in records.iter() {
        let path = Path::new(&record.path);
        let read = jsonld(path).map_err(|source| CheckError::Read {
            path: record.path.clone(),
            source,
        })?;
        match read {
            Ok(document) => drop(set.record(path, &document)?),
            Err(problem) => found.push(format!("{}: {problem}", record.path)),
        }
        let lines = demands(record).into_iter();
        found.extend(lines.map(|line| format!("{}: {line}", record.path)));
    }
    let in_process = check_processes(records);
    let report = set.finish();
    let problems = report.problems.iter();
    let new = problems.filter(|problem| !is_told(problem, records, &in_process));
    found.extend(new.map(line));
    let notes = report.notes.into_iter();
    found.extend(notes.map(|note| format!("the check is not complete: {note}")));
    found.extend(in_process);
    Ok(found)
}

/// A document in the form that the check reads, or what is wrong with it.
fn jsonld(file: &Path) -> std::io::Result<Result<Value, String>> {
    let text = std::fs::read_to_string(file)?;
    let read = mif_frontmatter::parse_markdown(&text);
    let read = read.and_then(|(front, body)| mif_frontmatter::md_to_jsonld(&front, &body));
    Ok(read.map_err(|error| error.to_string()))
}

/// What each record of a process has to name. MIF leaves these to the record.
fn demands(record: &Record) -> Vec<String> {
    let (ontology, kind) = (record.ontology(), record.kind());
    let id = &ontology["id"];
    let mut found = Vec::new();
    if id.as_str().is_none_or(str::is_empty) {
        found.push(format!("ontology {} is not loaded", shown(id)));
    } else if ontology["version"].is_null() {
        found.push("names no version of its ontology".to_owned());
    }
    if record.data()["namespace"].is_null() {
        found.push("namespace nothing is not declared".to_owned());
    }
    if kind.is_empty() {
        let kind = shown(&record.entity()["entity_type"]);
        found.push(format!("entity type {kind} is not defined"));
    }
    found
}

/// Whether the rules for a process name the problem already: they too ask for every target, and
/// for one file for each entity. A target in a linked bundle is out of the set, so it is missing,
/// whatever type it has there.
fn is_told(problem: &CheckFinding, records: &Records, told: &[String]) -> bool {
    let file = problem.file.as_deref().unwrap_or_default();
    let link = records.iter().find(|r| r.path == file).and_then(|record| {
        let at = problem.place.strip_prefix("relationships[")?;
        let at: usize = at.strip_suffix(']')?.parse().ok()?;
        record.data()["relationships"].get(at)
    });
    let is_text = |part: &Value| part.as_str().is_some_and(|text| !text.is_empty());
    if link.is_some_and(|link| !is_text(&link["type"]) || !is_text(&link["target"])) {
        return told.contains(&format!(
            "{file}: has a relationship without a type and a target"
        ));
    }
    match problem.code {
        ProblemCode::RepeatedEntity => {
            let start = format!("{}: several files claim this entity", problem.place);
            told.iter().any(|line| line.starts_with(&start))
        },
        ProblemCode::MissingTarget | ProblemCode::ForbiddenTarget => link.is_some_and(|link| {
            let (kind, target) = (shown(&link["type"]), shown(&link["target"]));
            told.contains(&format!(
                "{file}: {kind}: target {target} is not in the set"
            ))
        }),
        _ => false,
    }
}

fn line(problem: &CheckFinding) -> String {
    let whose = match (&problem.file, &problem.ontology) {
        (Some(file), _) => format!("{file}: "),
        (None, Some(ontology)) => format!("ontology {ontology}: "),
        (None, None) => String::new(),
    };
    let CheckFinding {
        code,
        place,
        message,
        ..
    } = problem;
    format!("{whose}{code} at {place}: {message}")
}
