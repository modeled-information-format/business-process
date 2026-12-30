//! The records of a process as an RDF graph, by way of their JSON-LD.

mod context;
mod error;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

pub use context::ontology_context;
use context::{NS, lost, of_mif, of_ontology};
pub use error::GraphError;
use mif_ontology::{OntologyDefinition, load_definitions_from_dir};
use oxjsonld::JsonLdParser;
use oxrdf::vocab::rdf;
use oxrdf::{BlankNode, NamedNode, NamedOrBlankNode, Term, Triple};
use oxttl::TurtleParser;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::entities::token;
use crate::log::hex;
use crate::records::Record;
use crate::{CheckError, Records, check_records};

/// What stands before an address in a record that is not whole, such as the `sourceRef` `sop.md`. RDF has only
/// whole addresses, and `.invalid` says that nothing is to be found there.
const BASE: &str = "https://records.invalid/";

/// The lists of a record without an order, whose parts are things of their own.
const UNORDERED: [&str; 4] = ["relationships", "entities", "citations", "documents"];

/// The records as RDF.
#[derive(Debug)]
pub struct Graph {
    lines: BTreeSet<String>,
    /// How many records it holds.
    pub records: usize,
    /// How many links between records and entities it holds.
    pub links: usize,
    /// What the records say, but the graph does not: the file, and the place in its front matter.
    pub lost: Vec<String>,
}

impl Graph {
    /// The graph in N-Triples: one statement on each line, in the order of the letters.
    pub fn to_text(&self) -> String {
        let lines = self.lines.iter();
        lines.fold(String::new(), |text, line| text + line + " .\n")
    }

    /// How many statements it holds.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether it holds no statement. [`graph`] never returns such a one.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    fn add(&mut self, triple: &Triple) {
        self.lines.insert(triple.to_string());
    }
}

/// The records of a folder as one graph, if their check finds no problem.
///
/// Each record becomes the RDF of its JSON-LD. Two kinds of statement stand beside that, so that a query can follow the
/// links: one for each link from record to record, with the address of the link between them, and
/// one for the entity type of each record. `mappings` is Turtle that is added as it is.
///
/// # Errors
///
/// Fails if the check finds a problem, or if a record, an ontology or the mappings cannot be used.
pub fn graph(
    records: &Records,
    ontologies: &Path,
    mappings: Option<&str>,
) -> Result<Graph, GraphError> {
    let problems = check_records(records, ontologies)?;
    if !problems.is_empty() {
        return Err(GraphError::Problems { problems });
    }
    let mut making = Making {
        records,
        definitions: load_definitions_from_dir(ontologies)?,
        mif: of_mif()?,
        contexts: BTreeMap::new(),
        graph: Graph {
            lines: BTreeSet::new(),
            records: 0,
            links: 0,
            lost: Vec::new(),
        },
    };
    let mut all_links = 0;
    for record in records.iter() {
        making.add(record)?;
        all_links += record.data()["relationships"]
            .as_array()
            .map_or(0, Vec::len);
    }
    let mut graph = making.graph;
    if (graph.records, graph.links) != (records.len(), all_links) {
        return Err(GraphError::Count {
            records: graph.records,
            links: graph.links,
            all_records: records.len(),
            all_links,
        });
    }
    for triple in TurtleParser::new().for_slice(mappings.unwrap_or_default()) {
        graph.add(&triple.map_err(|error| GraphError::Mappings(error.to_string()))?);
    }
    Ok(graph)
}

/// The text as part of an address. In the schema of MIF a `sourceRef` is any text, but in its context an address, and
/// one with a space in it would be lost.
fn as_address(text: &str) -> String {
    let mut made = String::new();
    for sign in text.chars() {
        if sign.is_whitespace() || sign.is_control() || "<>\"{}|\\^`".contains(sign) {
            let mut bytes = [0; 4];
            for byte in sign.encode_utf8(&mut bytes).bytes() {
                made.push('%');
                made.push_str(&hex(&[byte]).to_uppercase());
            }
        } else {
            made.push(sign);
        }
    }
    made
}

/// The work on one graph.
struct Making<'a> {
    records: &'a Records,
    definitions: HashMap<String, OntologyDefinition>,
    mif: Value,
    /// The context of each ontology that a record follows.
    contexts: BTreeMap<String, Value>,
    graph: Graph,
}

impl Making<'_> {
    fn add(&mut self, record: &Record) -> Result<(), GraphError> {
        let failed = |reason: String| GraphError::Record {
            path: record.path.clone(),
            reason,
        };
        let mut document = self.document(record)?;
        let id = record.ontology()["id"].as_str().unwrap_or_default();
        if !self.contexts.contains_key(id) {
            let context = of_ontology(&self.definitions, id)?;
            self.contexts.insert(id.to_owned(), context);
        }
        let own = self.contexts.get(id).unwrap_or(&Value::Null);
        let lost = lost(&document, &[own, &self.mif]).into_iter();
        let lost = lost.map(|place| format!("{}: {place}", record.path));
        self.graph.lost.extend(lost);
        document["@context"] = json!([self.mif, own]);

        let parser = JsonLdParser::new().with_base_iri(BASE);
        let parser = parser.map_err(|error| failed(error.to_string()))?;
        let text = document.to_string();
        let mut names = Names::new(&record.urn);
        let mut all = Vec::new();
        for quad in parser.for_slice(&text) {
            let quad = quad.map_err(|error| failed(error.to_string()))?;
            all.push(names.rename(Triple::from(quad)));
        }
        self.count(record, &all).map_err(failed)?;
        for triple in &all {
            self.graph.add(triple);
        }
        Ok(())
    }

    /// The JSON-LD of a record. Nothing in it depends on the order in which its parts were written, and each link has the
    /// address of the record that it leads to.
    fn document(&self, record: &Record) -> Result<Value, GraphError> {
        let failed = |reason: String| GraphError::Record {
            path: record.path.clone(),
            reason,
        };
        let text = std::fs::read_to_string(&record.path).map_err(|source| CheckError::Read {
            path: record.path.clone(),
            source,
        })?;
        let read = mif_frontmatter::parse_markdown(&text);
        let read = read.and_then(|(front, body)| mif_frontmatter::md_to_jsonld(&front, &body));
        let mut document = read.map_err(|error| failed(error.to_string()))?;
        if let Some(source) = document["provenance"]["sourceRef"].as_str() {
            document["provenance"]["sourceRef"] = json!(as_address(source));
        }
        let links = document["relationships"].as_array_mut();
        for link in links.into_iter().flatten() {
            let to = link["target"].as_str().unwrap_or_default();
            if let Some(to) = self.records.follow(record, to) {
                link["target"] = json!(to.urn);
            }
        }
        Ok(sorted(document, ""))
    }

    /// Adds the statements that lie beside the JSON-LD, and counts the record and its links.
    fn count(&mut self, record: &Record, all: &[Triple]) -> Result<(), String> {
        let node = |address: String| NamedNode::new(address).map_err(|error| error.to_string());
        let own = NamedOrBlankNode::from(node(record.urn.clone())?);
        let of_kind = node(format!("{NS}entityType/{}", token(record.kind())))?;
        self.graph
            .add(&Triple::new(own.clone(), rdf::TYPE, of_kind));
        let concept = Term::from(node(format!("{NS}Concept"))?);
        let is_record = |one: &&Triple| one.subject == own && one.object == concept;
        self.graph.records += all.iter().filter(is_record).count();

        let (kind, target) = (
            node(format!("{NS}relationshipType"))?,
            node(format!("{NS}target"))?,
        );
        let of = |name: &NamedNode| -> BTreeMap<String, NamedNode> {
            let named = all.iter().filter(|one| one.predicate == *name);
            let ends = named.filter_map(|one| match &one.object {
                Term::NamedNode(to) => Some((one.subject.to_string(), to.clone())),
                _ => None,
            });
            ends.collect()
        };
        let targets = of(&target);
        for (link, kind) in of(&kind) {
            if let Some(to) = targets.get(&link) {
                self.graph.links += 1;
                self.graph.add(&Triple::new(own.clone(), kind, to.clone()));
            }
        }
        Ok(())
    }
}

/// The names of the nodes that have no address. A program gives them at random, so they get new ones here: from
/// the record, and from the place in it.
struct Names {
    start: String,
    known: HashMap<BlankNode, BlankNode>,
}

impl Names {
    fn new(urn: &str) -> Self {
        let digest = hex(&Sha256::digest(urn.as_bytes()));
        Self {
            start: digest.chars().take(24).collect(),
            known: HashMap::new(),
        }
    }

    fn name(&mut self, node: BlankNode) -> BlankNode {
        let next = self.known.len() + 1;
        let new = || BlankNode::new_unchecked(format!("r{}n{next}", self.start));
        self.known.entry(node).or_insert_with(new).clone()
    }

    fn rename(&mut self, triple: Triple) -> Triple {
        let Triple {
            subject,
            predicate,
            object,
        } = triple;
        let subject = match subject {
            NamedOrBlankNode::BlankNode(node) => self.name(node).into(),
            named @ NamedOrBlankNode::NamedNode(_) => named,
        };
        let object = match object {
            Term::BlankNode(node) => self.name(node).into(),
            other => other,
        };
        Triple::new(subject, predicate, object)
    }
}

/// The value with its names in order, and also the lists that have none of their own.
fn sorted(value: Value, name: &str) -> Value {
    match value {
        Value::Object(parts) => {
            let parts: BTreeMap<String, Value> = parts.into_iter().collect();
            let parts = parts.into_iter().map(|(name, value)| {
                let value = sorted(value, &name);
                (name, value)
            });
            Value::Object(parts.collect::<Map<_, _>>())
        },
        Value::Array(parts) => {
            let mut parts: Vec<Value> = parts.into_iter().map(|one| sorted(one, "")).collect();
            if UNORDERED.contains(&name) {
                parts.sort_by_cached_key(ToString::to_string);
            }
            Value::Array(parts)
        },
        other => other,
    }
}
