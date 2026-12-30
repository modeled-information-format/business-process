//! The check of each record against the ontology that it names. The rules are those of MIF, in the
//! crates `mif-ontology` and `mif-resolve`. Here is only what a process asks beyond them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mif_ontology::{OntologyCheck, ProblemCode};
use mif_resolve::{CheckFinding, Identifier, RecordSetCheck, is_path};
use serde_json::{Value, json};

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
    let check = load(ontologies)?;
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
    let new = problems.filter(|problem| {
        !is_told(problem, records, &in_process) && !is_elsewhere(problem, records)
    });
    found.extend(new.map(line));
    for record in records.iter() {
        let own = report.problems.iter();
        let own = own.filter(|p| p.file.as_deref() == Some(record.path.as_str()));
        let lines = passed_over(record, records, &own.collect::<Vec<_>>()).into_iter();
        found.extend(lines.map(|line| format!("{}: {line}", record.path)));
    }
    found.extend(two_bundles(records));
    let entities = records.entity_problems();
    let unused: BTreeSet<_> = (entities.iter())
        .filter_map(|line| line.split_once(": is not used, "))
        .map(|(file, _)| place(file))
        .collect();
    let notes = report.notes.into_iter().filter(|note| {
        let file = note.split_once(" is not used: the record of an entity is ");
        // Before the file stands the root of the bundle
        let file = file.map(|(file, _)| file.rsplit_once(": ").map_or(file, |(_, file)| file));
        !file.is_some_and(|file| unused.contains(&place(file))) && !is_shared_here(note, records)
    });
    found.extend(notes.map(|note| format!("the check is not complete: {note}")));
    found.extend(in_process);
    Ok(found)
}

/// Every problem in the records as JSON: `what` it is, and in `elements` the `entity_id` of the record that it is in.
/// It is the answer of [`check_records`], with nothing left out.
///
/// # Errors
///
/// Fails as [`check_records`] does.
pub fn still_missing(records: &Records, ontologies: &Path) -> Result<Value, CheckError> {
    let problems = check_records(records, ontologies)?.into_iter();
    let ids: BTreeMap<&str, &Value> = (records.iter())
        .map(|record| (record.path.as_str(), &record.entity()["entity_id"]))
        .collect();
    let entry = |line: String| {
        // A path can hold a colon and a space itself, so the name of a file decides
        let mut ends = line.match_indices(": ").map(|(at, _)| line.split_at(at));
        let place = ends.find_map(|(path, rest)| ids.get(path).map(|id| (*id, rest)));
        place.map_or_else(
            || json!({"what": line, "elements": []}),
            |(id, rest)| json!({"what": rest.trim_start_matches(": "), "elements": [id]}),
        )
    };
    Ok(problems.map(entry).collect())
}

/// Whether the folder has ontologies that a check can use.
///
/// # Errors
///
/// Fails if it has none, or if one of them cannot be used.
pub fn can_check(ontologies: &Path) -> Result<(), CheckError> {
    load(ontologies).map(drop)
}

fn load(ontologies: &Path) -> Result<OntologyCheck, CheckError> {
    let check = OntologyCheck::load(ontologies)?;
    if check.is_empty() {
        return Err(CheckError::NoOntologies {
            folder: ontologies.display().to_string(),
        });
    }
    Ok(check)
}

/// A document in the form that the check reads, or what is wrong with it.
fn jsonld(file: &Path) -> std::io::Result<Result<Value, String>> {
    let text = std::fs::read_to_string(file)?;
    let read = mif_frontmatter::parse_markdown(&text);
    let read = read.and_then(|(mut front, body)| {
        // Beside an `@id`, the `id` and the `type` would not be looked at
        if front.contains_key("id") {
            front.remove("@id");
        }
        mif_frontmatter::md_to_jsonld(&front, &body)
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
    let other = &record.data()["@id"];
    if !other.is_null() && other.as_str() != Some(&record.urn) {
        found.push(format!("the @id {} is not that of its id", shown(other)));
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
/// is no text, a link type that is not spelled as the ontology spells it, and a link to a record
/// that MIF does not look for. The rules for a process look for the exact name. `own` has the problems of the record that are known.
fn passed_over(record: &Record, records: &Records, own: &[&CheckFinding]) -> Vec<String> {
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
        let is_known = |code| (own.iter()).any(|one| one.code == code && one.place == place);
        let (Some(name), Some(target)) = (link["type"].as_str(), link["target"].as_str()) else {
            continue;
        };
        if token(name) != name && !is_known(ProblemCode::UndeclaredRelationship) {
            found.push(format!(
                "undeclared-relationship at {place}: '{name}' has to be written in lowercase with hyphens"));
        }
        if !is_judged(record, target, records) && !is_known(ProblemCode::MissingTarget) {
            found.push(format!(
                "missing-target at {place}: MIF tools do not look for the record that '{target}' names"
            ));
        }
    }
    found
}

/// Whether MIF looks for the target, if that is a record of the set. It passes over an address with
/// a word that MIF reserves, a path that reads as a web address, and the pages `index.md` and `log.md`.
fn is_judged(record: &Record, target: &str, records: &Records) -> bool {
    let Some(end) = records.follow(record, target) else {
        return true;
    };
    match Identifier::parse(target).identifier {
        Ok(Identifier::Concept(_) | Identifier::Entity { .. }) => true,
        Ok(Identifier::NotAUrn) => {
            // A symbolic link counts by the file that it leads to
            let is_page = |file: &Path| {
                file.file_name()
                    .is_some_and(|name| name == "index.md" || name == "log.md")
            };
            is_path(target) && !is_page(Path::new(&end.path)) && !is_page(&place(&end.path))
        },
        _ => false,
    }
}

/// Whether a problem is about an entity that no record of the set claims or links to: one that is
/// repeated somewhere else in the bundle.
fn is_elsewhere(problem: &CheckFinding, records: &Records) -> bool {
    if problem.code != ProblemCode::RepeatedEntity {
        return false;
    }
    let (_, is_claimed) = files_elsewhere(problem, records);
    let is_linked = records.iter().any(|record| {
        let links = record.data()["relationships"].as_array();
        let mut links = links.into_iter().flatten();
        links.any(|link| link["target"].as_str() == Some(problem.place.as_str()))
    });
    !is_claimed && !is_linked
}

/// Whether a note is about records with one `id` that are all in the set, and in one bundle. The rules for a process
/// name these.
fn is_shared_here(note: &str, records: &Records) -> bool {
    let Some((count, rest)) = note.split_once(" documents have the id '") else {
        return false;
    };
    let Some((urn, _)) = rest.split_once('\'') else {
        return false;
    };
    let urn = urn.to_lowercase();
    let here = records.iter().filter(|record| record.address() == urn);
    let roots: Vec<_> = here.map(|record| &record.root).collect();
    count.parse() == Ok(roots.len()) && roots.windows(2).all(|two| two.first() == two.last())
}

/// The bundles whose folder `.mif` has no `config.yaml`, inside one that has it. MIF tools take the
/// outer one for the bundle, and the rules for a process the inner one.
fn two_bundles(records: &Records) -> Vec<String> {
    let has_config = |root: &Path| root.join(".mif/config.yaml").is_file();
    let roots: BTreeSet<_> = records.iter().map(|record| &record.root).collect();
    let inner = roots.into_iter().filter_map(|root| {
        let is_open = root.join(".mif").is_dir() && !has_config(root);
        let outer = root.ancestors().skip(1).find(|above| has_config(above));
        outer.filter(|_| is_open).map(|outer| (root, outer))
    });
    let lines = inner.map(|(root, outer)| {
        format!(
            "the check is not complete: {}/.mif has no config.yaml, so MIF tools take {} for the bundle",
            root.display(),
            outer.display()
        )
    });
    lines.collect()
}

/// The place of a file, by which two spellings of it are compared.
fn place(file: &str) -> PathBuf {
    let file = Path::new(file);
    file.canonicalize().unwrap_or_else(|_| file.to_path_buf())
}

/// What is left of the files that a problem about a repeated entity names, without those of the
/// set, and whether there was one of the set. A name can hold the comma that divides them.
fn files_elsewhere(problem: &CheckFinding, records: &Records) -> (String, bool) {
    let (_, files) = (problem.message.split_once("not judged: ")).unwrap_or_default();
    let mut claiming = records.claiming(&problem.place);
    claiming.sort_by_key(|path| std::cmp::Reverse(path.len()));
    let mut left = files.to_owned();
    for path in claiming {
        let resolved = place(path).display().to_string();
        let file = if left.contains(&resolved) {
            &resolved
        } else {
            path
        };
        left = left.replacen(file, "", 1);
    }
    let is_ours = left.len() < files.len();
    (left.replace(", ", ""), is_ours)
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
            files_elsewhere(problem, records).0.is_empty()
                && told.iter().any(|line| line.starts_with(&start))
        },
        ProblemCode::MissingTarget | ProblemCode::ForbiddenTarget => link.is_some_and(|link| {
            let (kind, target) = (shown(&link["type"]), shown(&link["target"]));
            told.contains(&format!(
                "{file}: {kind}: target {target} is not in the set"
            ))
        }),
        // `demands` asks for a type
        ProblemCode::UnknownType => {
            (records.iter()).any(|record| record.path == file && record.kind().is_empty())
        },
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
