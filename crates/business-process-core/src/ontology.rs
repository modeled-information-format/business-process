//! The check of each record against the ontology that it names. The rules are those of MIF, in the
//! crates `mif-ontology` and `mif-resolve`. Here is only what a process asks beyond them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use mif_ontology::{OntologyCheck, ProblemCode};
use mif_resolve::{CheckFinding, RecordSetCheck};
use serde_json::Value;

use crate::entities::token;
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
    if check.is_empty() {
        return Err(CheckError::NoOntologies {
            folder: ontologies.display().to_string(),
        });
    }
    let mut set = RecordSetCheck::new(check, true, |file| Ok(jsonld(file)?.ok()));
    // Each file too: one that is new to the set makes it read the whole folder again
    let files = records.iter().map(|record| PathBuf::from(&record.path));
    let given: Vec<_> = files.chain([records.folder().to_path_buf()]).collect();
    set.give(&given);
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
    for record in records.iter() {
        let own = report.problems.iter();
        let own = own.filter(|p| p.file.as_deref() == Some(record.path.as_str()));
        let lines = passed_over(record, &own.collect::<Vec<_>>()).into_iter();
        found.extend(lines.map(|line| format!("{}: {line}", record.path)));
    }
    let entities = records.entity_problems();
    let unused: BTreeSet<_> = (entities.iter())
        .filter_map(|line| line.split_once(": is not used, "))
        .map(|(file, _)| place(file))
        .collect();
    let notes = report.notes.into_iter().filter(|note| {
        let file = note.split_once(" is not used: the record of an entity is ");
        // Before the file stands the root of the bundle
        let file = file.map(|(file, _)| file.rsplit_once(": ").map_or(file, |(_, file)| file));
        let shared = note.split_once(" documents have the id 'urn:mif:");
        let shared = shared.and_then(|(_, rest)| rest.split_once('\''));
        let shared = shared.map(|(id, _)| format!(": id {id} is also in "));
        !file.is_some_and(|file| unused.contains(&place(file)))
            && !shared.is_some_and(|told| in_process.iter().any(|line| line.contains(&told)))
    });
    found.extend(notes.map(|note| format!("the check is not complete: {note}")));
    found.extend(in_process);
    Ok(found)
}

/// A document in the form that the check reads, or what is wrong with it.
fn jsonld(file: &Path) -> std::io::Result<Result<Value, String>> {
    let text = std::fs::read_to_string(file)?;
    let read = mif_frontmatter::parse_markdown(&text);
    let read = read.and_then(|(front, body)| {
        let mut document = mif_frontmatter::md_to_jsonld(&front, &body)?;
        // With an `@id` in the front matter, `id` and `type` are left as they are, and not looked at
        if let Some(id) = front.get("id").and_then(|id| id.as_str()) {
            document["@id"] = format!("urn:mif:{id}").into();
            let kind = front.get("type").and_then(|kind| kind.as_str());
            document["conceptType"] = kind.into();
        }
        Ok(document)
    });
    Ok(read.map_err(|error| error.to_string()))
}

/// What each record of a process has to name. MIF leaves these to the record.
fn demands(record: &Record) -> Vec<String> {
    let (ontology, kind) = (record.ontology(), record.kind());
    let id = &ontology["id"];
    let mut found = Vec::new();
    for (name, part) in [("entity", record.entity()), ("ontology", ontology)] {
        if !part.is_null() && !part.is_object() {
            found.push(format!("{name} is not a set of fields"));
        }
    }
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

/// What MIF accepts, or does not look at, though a process cannot use it: a version or a type that
/// is no text, and a link type that is not spelled as the ontology spells it. The rules for a
/// process look for the exact name. `own` has the problems of the record that are known.
fn passed_over(record: &Record, own: &[&CheckFinding]) -> Vec<String> {
    let known = |code| own.iter().any(|problem| problem.code == code);
    let mut found = Vec::new();
    let ontology = record.ontology();
    if ontology["id"].as_str().is_none_or(str::is_empty) || known(ProblemCode::OntologyNotFound) {
        return found;
    }
    let version = &ontology["version"];
    if !version.is_null() && !version.is_string() {
        let version = shown(version);
        found.push(format!(
            "version-mismatch at ontology.version: the version {version} is not text"
        ));
    }
    let kind = &record.data()["type"];
    if !kind.is_string() && !record.kind().is_empty() && !known(ProblemCode::UnknownType) {
        let kind = shown(kind);
        found.push(format!(
            "wrong-base-type at type: the type {kind} is not text"
        ));
    }
    let links = record.data()["relationships"].as_array();
    for (at, link) in links.into_iter().flatten().enumerate() {
        let place = format!("relationships[{at}]");
        let is_known = (own.iter()).any(|problem| {
            problem.code == ProblemCode::UndeclaredRelationship && problem.place == place
        });
        let (Some(name), Some(_)) = (link["type"].as_str(), link["target"].as_str()) else {
            continue;
        };
        if token(name) != name && !is_known {
            found.push(format!(
                "undeclared-relationship at {place}: '{name}' has to be written '{}'",
                token(name)
            ));
        }
    }
    found
}

/// The place of a file, by which two spellings of it are compared.
fn place(file: &str) -> PathBuf {
    let file = Path::new(file);
    file.canonicalize().unwrap_or_else(|_| file.to_path_buf())
}

/// The files that a line about a repeated entity names after `start`.
fn files_after(line: &str, start: &str) -> Option<BTreeSet<PathBuf>> {
    let (_, files) = line.split_once(start)?;
    Some(files.split(", ").map(place).collect())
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
            let files = files_after(&problem.message, "not judged: ");
            files.is_some_and(|files| {
                let mut lines = told.iter().filter(|line| line.starts_with(&start));
                lines.any(|line| {
                    files_after(line, "none of them: ").is_some_and(|told| files.is_subset(&told))
                })
            })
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
