//! The JSON-LD context of an ontology: which address each attribute and each link has in RDF.
//!
//! The context of MIF knows no ontology, so what a record says in the terms of one would be lost. MIF epic 425 is to
//! make such a context for every ontology. Until then, this module makes it. The addresses and the forms of
//! the values are those of the cases of that epic, so that a graph stays the same when this module goes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use mif_ontology::{OntologyDefinition, ResolvedOntology, load_definitions_from_dir};
use serde_json::{Map, Value, json};

use super::GraphError;
use crate::log::hex;

/// Where the names of MIF are.
pub(super) const NS: &str = "https://mif-spec.dev/ns/";

/// The attributes for which the context of MIF has a term with the same meaning.
const OF_MIF: [&str; 3] = ["name", "entity_type", "entity_id"];

/// The JSON-LD context of MIF, as at commit c2e5e00f64995f53d179bd94c0a6219502dd393d of its repository. The published one
/// is older, and has no term for `properties`.
const MIF: &str = include_str!("../../../../ontologies/mif.context.jsonld");

/// What the context of MIF holds.
pub(super) fn of_mif() -> Result<Value, GraphError> {
    let whole: Value = serde_json::from_str(MIF).map_err(GraphError::Context)?;
    Ok(whole["@context"].clone())
}

/// How a value is written in RDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// A literal.
    Plain,
    /// A list of literals, in its order.
    List,
    /// One JSON value. Nothing in it is lost, but a query sees it only as a whole.
    Json,
}

/// The context for the records that follow the ontology `id`, from the ontologies in a folder. It goes after that of MIF.
///
/// # Errors
///
/// Fails if the ontology, or one that it extends, is not there or cannot be used.
pub fn ontology_context(ontologies: &Path, id: &str) -> Result<Value, GraphError> {
    let all = load_definitions_from_dir(ontologies)?;
    Ok(json!({"@context": of_ontology(&all, id)?}))
}

pub(super) fn of_ontology(
    all: &HashMap<String, OntologyDefinition>,
    id: &str,
) -> Result<Value, GraphError> {
    let mif = of_mif()?;
    let resolved = ResolvedOntology::resolve(id, all)?;
    // The most basic ontology first
    let chain: Vec<&OntologyDefinition> = (resolved.chain().iter())
        .filter_map(|(id, _)| all.get(id))
        .collect();
    let mut links = mif["relationships"].clone();
    let core = &mif["relationships"]["@context"]["type"]["@context"];
    let mut names = core.clone();
    let declared = owners(&chain, |one| {
        one.relationships.keys().map(String::as_str).collect()
    });
    for (name, from) in declared.iter().filter(|(name, _)| core[**name].is_null()) {
        names[*name] = json!(address(from, "relationship", name));
    }
    links["@context"]["type"]["@context"] = names;
    Ok(json!({
        "@version": 1.1,
        "ontology": {
            "@id": format!("{NS}ontology"),
            "@context": {"@base": format!("{NS}ontology/")},
        },
        "entity": {
            "@id": format!("{NS}entity"),
            "@type": "@id",
            "@context": attributes(&chain),
        },
        "relationships": links,
    }))
}

/// The address of an attribute or a link of an ontology.
fn address(ontology: &str, kind: &str, name: &str) -> String {
    format!("{NS}ontology/{ontology}/{kind}/{name}")
}

/// The attributes that the types and traits of one ontology state. A name can come more than once.
fn own_attributes(ontology: &OntologyDefinition) -> Vec<(&str, &Value)> {
    let types = ontology.entity_types.iter();
    let types = types.filter_map(|one| one.properties()).flatten();
    let types = types.map(|(name, schema)| (name.as_str(), schema));
    let traits = ontology.traits.values().flat_map(|one| &one.fields);
    let traits = traits.map(|(name, schema)| (name.as_str(), schema));
    types.chain(traits).collect()
}

/// A term for each attribute of the types and traits.
fn attributes(chain: &[&OntologyDefinition]) -> Value {
    let owners = owners(chain, |one| {
        own_attributes(one).iter().map(|(name, _)| *name).collect()
    });
    let mut found: BTreeMap<&str, (&str, Form)> = BTreeMap::new();
    for (name, schema) in chain.iter().flat_map(|one| own_attributes(one)) {
        let mut form = form(schema);
        // One name has one term. Where two types differ on it, JSON holds the values of both
        if found.get(name).is_some_and(|(_, other)| *other != form) {
            form = Form::Json;
        }
        let from = owners.get(name).copied().unwrap_or_default();
        found.insert(name, (from, form));
    }
    let terms = found.into_iter().filter(|(name, _)| !OF_MIF.contains(name));
    let terms = terms.map(|(name, (ontology, form))| {
        let mut term = json!({"@id": address(ontology, "attribute", name)});
        match form {
            Form::Plain => {},
            Form::List => term["@container"] = json!("@list"),
            Form::Json => term["@type"] = json!("@json"),
        }
        (name.to_owned(), term)
    });
    Value::Object(terms.collect::<Map<_, _>>())
}

fn form(schema: &Value) -> Form {
    let is_plain = |schema: &Value| schema["type"].as_str().is_some_and(is_scalar);
    if is_plain(schema) {
        Form::Plain
    } else if schema["type"] == "array" && is_plain(&schema["items"]) {
        Form::List
    } else {
        Form::Json
    }
}

fn is_scalar(kind: &str) -> bool {
    matches!(kind, "string" | "number" | "integer" | "boolean")
}

/// The ontology whose address each name has: the one that it comes from, also where another one states it again. If the
/// parents of an ontology give a name different addresses, that ontology gives it its own. In `chain`, each ontology
/// stands behind those that it extends. The last one is asked for.
fn owners<'a>(
    chain: &[&'a OntologyDefinition],
    own: impl Fn(&'a OntologyDefinition) -> Vec<&'a str>,
) -> BTreeMap<&'a str, &'a str> {
    let mut above: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut known: BTreeMap<&str, BTreeMap<&str, &str>> = BTreeMap::new();
    let mut last = BTreeMap::new();
    for ontology in chain {
        let id = ontology.metadata.id.as_str();
        let parents: Vec<&str> = ontology
            .metadata
            .extends
            .iter()
            .map(String::as_str)
            .collect();
        let is_above =
            |one: &str, other: &&str| above.get(other).is_some_and(|all| all.contains(one));
        // A parent that another parent extends adds nothing
        let near = parents
            .iter()
            .filter(|one| !parents.iter().any(|other| is_above(one, other)));
        let mut given: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for (name, from) in near.filter_map(|one| known.get(one)).flatten() {
            given.entry(name).or_default().insert(from);
        }
        let one = |all: BTreeSet<&'a str>| match all.len() {
            1 => all.first().copied().unwrap_or(id),
            _ => id,
        };
        let mut mine: BTreeMap<&str, &str> = given
            .into_iter()
            .map(|(name, all)| (name, one(all)))
            .collect();
        for name in own(ontology) {
            mine.entry(name).or_insert(id);
        }
        let mut all: BTreeSet<&str> = parents
            .iter()
            .filter_map(|one| above.get(one))
            .flatten()
            .copied()
            .collect();
        all.extend(parents);
        above.insert(id, all);
        last.clone_from(&mine);
        known.insert(id, mine);
    }
    last
}

/// The keys of a document that no term of the contexts covers, and addresses that are none. RDF does not have them.
pub(super) fn lost(document: &Value, contexts: &[&Value]) -> Vec<String> {
    let mut found = Vec::new();
    let mut todo = vec![(String::new(), document, contexts.to_vec())];
    while let Some((place, value, active)) = todo.pop() {
        let parts = match value {
            Value::Array(parts) => {
                todo.extend(
                    parts
                        .iter()
                        .map(|part| (place.clone(), part, active.clone())),
                );
                continue;
            },
            Value::Object(parts) => parts,
            _ => continue,
        };
        for (key, value) in parts
            .iter()
            .filter(|(key, value)| !key.starts_with('@') && !value.is_null())
        {
            let start = if place.is_empty() { "" } else { "." };
            let place = format!("{place}{start}{key}");
            let term = active
                .iter()
                .map(|one| &one[key.as_str()])
                .find(|term| !term.is_null());
            let is_known = active.iter().any(|one| !one["@vocab"].is_null());
            let Some(term) = term else {
                found.extend((!is_known).then_some(place));
                continue;
            };
            let texts = value
                .as_array()
                .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
            let mut texts = texts.iter().filter_map(Value::as_str);
            if term["@type"] == "@id" && texts.any(|text| !is_address(text)) {
                found.push(place.clone());
            }
            if term["@type"] != "@json" {
                let own = Some(&term["@context"]).filter(|own| !own.is_null());
                let active = own.into_iter().chain(active.iter().copied()).collect();
                todo.push((place, value, active));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

/// Makes an address of each text that stands where the contexts want one. MIF lets a `sourceRef` and the id of an entity
/// be any text, and one with a space in it would be lost.
pub(super) fn with_addresses(document: &mut Value, active: &[&Value]) {
    match document {
        Value::Array(parts) => parts
            .iter_mut()
            .for_each(|part| with_addresses(part, active)),
        Value::Object(parts) => {
            for (key, value) in parts {
                let known = active.iter().map(|one| &one[key.as_str()]);
                let term = known
                    .into_iter()
                    .find(|term| !term.is_null())
                    .unwrap_or(&Value::Null);
                if key == "@id" || term == "@id" || term["@type"] == "@id" {
                    make_addresses(value);
                }
                if term["@type"] != "@json" {
                    let own = Some(&term["@context"]).filter(|own| !own.is_null());
                    let active: Vec<&Value> =
                        own.into_iter().chain(active.iter().copied()).collect();
                    with_addresses(value, &active);
                }
            }
        },
        _ => {},
    }
}

fn make_addresses(value: &mut Value) {
    match value {
        Value::String(text) => *text = as_address(text),
        Value::Array(all) => all.iter_mut().for_each(make_addresses),
        _ => {},
    }
}

/// The text as an address, or as one that can stand behind another. The signs that cannot be in one are written as `%`
/// and a number, such as `%20` for a space.
fn as_address(text: &str) -> String {
    let mild = escaped(text, |sign| {
        !(sign.is_whitespace() || sign.is_control() || "<>\"{}|\\^`".contains(sign))
    });
    if is_address(&mild) {
        return mild;
    }
    escaped(text, |sign| sign.is_alphanumeric() || "-._~".contains(sign))
}

fn escaped(text: &str, is_kept: impl Fn(char) -> bool) -> String {
    let mut made = String::new();
    for sign in text.chars() {
        if is_kept(sign) {
            made.push(sign);
            continue;
        }
        let mut bytes = [0; 4];
        for byte in sign.encode_utf8(&mut bytes).bytes() {
            made.push('%');
            made.push_str(&hex(&[byte]).to_uppercase());
        }
    }
    made
}

/// Whether this is an address, or can stand behind one. What stands before a first colon is the kind of an address.
fn is_address(text: &str) -> bool {
    let is_whole = |text: &str| oxrdf::NamedNode::new(text).is_ok();
    let first = text.split(['/', '?', '#']).next().unwrap_or_default();
    if first.contains(':') {
        is_whole(text)
    } else if text.starts_with("//") {
        is_whole(&format!("https:{text}"))
    } else {
        is_whole(&format!("{}{text}", super::BASE))
    }
}
