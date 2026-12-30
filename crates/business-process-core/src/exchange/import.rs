//! Takes the processes of a BPMN file into draft records.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::ids::{Ids, name as name_of};
use super::read::work::PEOPLE;
use super::read::{Draft, Found, read};
use crate::log::hex;
use crate::log::record::{plain, uuid, yaml};

const AGENT: &str = concat!("business-process ", env!("CARGO_PKG_VERSION"));

/// Why a BPMN file was not taken in.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ImportError {
    /// The file is not UTF-8 text.
    #[error("the file is not UTF-8 text")]
    NotText,
    /// The file refers to a document type, which could make a reader open other files.
    #[error("the file has a DOCTYPE line, which is not read")]
    DocumentType,
    /// The file is not valid XML.
    #[error("the file is not valid XML: {source}")]
    Xml {
        /// What is wrong, and where.
        source: roxmltree::Error,
    },
    /// The file is something else.
    #[error("the file is no BPMN 2.0 file")]
    NotBpmn,
    /// There is nothing to take in.
    #[error("the file has no process")]
    NoProcess,
    /// Two elements have one identifier, so no reference to it is clear.
    #[error("several elements have the id '{id}'")]
    Again {
        /// The identifier.
        id: String,
    },
    /// A name or an identifier that would fill the records.
    #[error("the element '{id}' has a name, an id or another attribute of more than 2000 bytes")]
    Long {
        /// The start of the identifier of the element.
        id: String,
    },
    /// The new evidence item cannot have this `entity_id`.
    #[error("--id '{id}' is empty, or an element of the file has it")]
    Id {
        /// The `entity_id`.
        id: String,
    },
    /// Nobody could find the source again.
    #[error("--source-ref is empty")]
    NoAddress,
}

impl ImportError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::NotText => "save the file as UTF-8",
            Self::DocumentType => "remove the DOCTYPE line from the file",
            Self::Xml { .. } => "export the file again; it may have been cut short",
            Self::NotBpmn => "export the process as BPMN 2.0 XML",
            Self::NoProcess => "name a file with a process; a pool alone holds none",
            Self::Again { .. } => {
                "give each element an id of its own, and correct what refers to it"
            },
            Self::Long { .. } => {
                "shorten it, or put a long text into the documentation of the element"
            },
            Self::Id { .. } => "choose another entity_id for the evidence item",
            Self::NoAddress => {
                "say where the file is kept, for example its address in a repository"
            },
        }
    }
}

/// The processes of a BPMN file, as drafts of records.
#[derive(Debug)]
pub struct BpmnImport {
    digest: String,
    found: Found,
}

impl BpmnImport {
    /// Reads a BPMN file.
    ///
    /// # Errors
    ///
    /// Fails if it is no BPMN file, holds no process, or uses an identifier twice.
    pub fn parse(content: &[u8]) -> Result<Self, ImportError> {
        let text = std::str::from_utf8(content).map_err(|_| ImportError::NotText)?;
        let digest = hex(&Sha256::digest(content));
        let found = read(text.trim_start_matches('\u{feff}'), &digest)?;
        Ok(Self { digest, found })
    }

    /// What was read, what was read in another way than the file has it, and what was left out.
    pub fn to_json(&self) -> Value {
        let drafts = &self.found.drafts;
        let count = |kinds: &[&str]| {
            drafts
                .iter()
                .filter(|one| kinds.contains(&one.kind))
                .count()
        };
        let definitions = drafts.iter().filter(|one| one.kind == "process-definition");
        json!({
            "processes": definitions.map(|one| one.id.as_str()).collect::<Vec<_>>(),
            "read": {
                "activities": count(&["process-activity"]),
                "decisions": count(&["decision-point"]),
                "events": count(&["process-event"]),
                "exceptions": count(&["process-exception"]),
                "flows": self.found.flows,
                "lanes": count(&PEOPLE) - self.found.performers,
                "performers": self.found.performers,
                "results": self.found.results,
            },
            "read_otherwise": self.found.otherwise.to_json(),
            "left_out": self.found.left.to_json(),
        })
    }

    /// The drafts as records, each with the name of its file, and an `evidence-item` for the BPMN
    /// file, on which they rest. The same file always gives the same `id` to each.
    ///
    /// # Errors
    ///
    /// Fails if the `entity_id` of the evidence item or the address of the file cannot be used.
    pub fn to_records(
        &self,
        evidence_id: &str,
        source_ref: &str,
        created: Timestamp,
    ) -> Result<Vec<(String, String)>, ImportError> {
        if source_ref.trim().is_empty() {
            return Err(ImportError::NoAddress);
        }
        let is_used = self.found.drafts.iter().any(|one| one.id == evidence_id);
        if evidence_id.trim().is_empty() || is_used {
            return Err(ImportError::Id {
                id: evidence_id.to_owned(),
            });
        }
        let created = created.to_string();
        let evidence = self.evidence(evidence_id, source_ref, &created);
        let mut files = Ids::default();
        // MIF uses these names for pages that are no records
        for taken in ["index", "log"] {
            files.of(taken);
        }
        let mut file = |id: &str| {
            // File systems allow some 255 signs
            let name: String = name_of(id).to_lowercase().chars().take(100).collect();
            files.of(&name)
        };
        let drafts = self.found.drafts.iter().chain([&evidence]);
        let names = drafts.map(|one| match one.kind {
            "evidence-item" => (one.urn.clone(), "The BPMN file".to_owned()),
            _ => (one.urn.clone(), one.name().to_owned()),
        });
        let names: BTreeMap<String, String> = names.collect();
        let mut all = vec![(
            file(evidence_id),
            record(&evidence, &names, source_ref, &created),
        )];
        for draft in &self.found.drafts {
            let mut draft = Draft {
                id: draft.id.clone(),
                urn: draft.urn.clone(),
                kind: draft.kind,
                entity: draft.entity.clone(),
                links: draft.links.clone(),
            };
            if draft.kind.starts_with("process-") || draft.kind == "decision-point" {
                draft.entity.insert("status".to_owned(), json!("draft"));
                let level = "evidence_level".to_owned();
                draft.entity.insert(level, json!("extracted"));
                draft.links.push(("evidenced-by", evidence.urn.clone()));
            }
            all.push((
                file(&draft.id),
                record(&draft, &names, source_ref, &created),
            ));
        }
        Ok(all)
    }

    fn evidence(&self, id: &str, source_ref: &str, created: &str) -> Draft {
        let processes = self.found.drafts.iter();
        let mut processes = processes.filter(|one| one.kind == "process-definition");
        let name = processes.next().map_or("", Draft::name);
        let day: String = created.chars().take(10).collect();
        let entity = json!({
            "name": format!("BPMN file: {name}"),
            "source_kind": "document",
            "source_ref": source_ref,
            "locator": "The whole file. The entity_id of a record is the id of its element, unless another record had it",
            "source_digest": format!("sha256:{}", self.digest),
            "captured_on": day,
            "extraction_method": "tool",
            "extractor_version": AGENT,
        });
        Draft {
            id: id.to_owned(),
            urn: format!("urn:mif:{}", uuid(&json!([self.digest, id, "evidence"]))),
            kind: "evidence-item",
            entity: entity.as_object().cloned().unwrap_or_default(),
            links: Vec::new(),
        }
    }
}

/// The draft as a record. The names are those of the records that links can lead to.
fn record(
    draft: &Draft,
    names: &BTreeMap<String, String>,
    source_ref: &str,
    created: &str,
) -> String {
    let (sort, namespace) = match draft.kind {
        "evidence-item" => ("episodic", "_episodic/evidence"),
        "role" | "organization-unit" => ("semantic", "semantic/business-architecture/organization"),
        "component" | "technology" => ("semantic", "_semantic/entities"),
        _ => ("procedural", "_procedural/processes"),
    };
    let about = if draft.kind == "evidence-item" {
        "The BPMN file from which these records were taken."
    } else {
        "Taken from a BPMN file. Nobody has confirmed it."
    };
    let mut entity = draft.entity.clone();
    entity.insert("entity_type".to_owned(), json!(draft.kind));
    entity.insert("entity_id".to_owned(), json!(draft.id));
    let links = draft.links.iter();
    let links = links.map(|(kind, to)| json!({"type": kind, "target": to}));
    let mut front = json!({
        "id": draft.urn.strip_prefix("urn:mif:").unwrap_or(&draft.urn),
        "type": sort,
        "created": created,
        "modified": created,
        "title": draft.name(),
        "summary": about,
        "namespace": namespace,
        "ontology": {
            "@type": "OntologyReference",
            "id": "business-process",
            "version": "0.3.0",
        },
        "entity": entity,
        "relationships": links.collect::<Value>(),
        "temporal": {"validFrom": created, "recordedAt": created},
        "provenance": {
            "sourceType": "system_generated",
            "sourceRef": source_ref,
            "agent": AGENT,
        },
    });
    if let Some(front) = front.as_object_mut().filter(|_| draft.links.is_empty()) {
        front.remove("relationships");
    }
    let mut record = "---".to_owned();
    yaml(&front, "\n", &mut record);
    record.extend(["\n---\n\n# ", &plain(draft.name()), "\n\n", about, "\n"]);
    if !draft.links.is_empty() {
        record.push_str("\n## Relationships\n\n");
    }
    for (kind, to) in &draft.links {
        let name = plain(names.get(to).unwrap_or(to));
        record.extend(["- ", kind, " [", &name, "](", to, ")\n"]);
    }
    record
}
