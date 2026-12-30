//! The control sheet of an automation, with the records that it was made from.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Records;
use crate::log::hex;
use crate::parts::Parts;
use crate::records::Record;
use crate::rules::shown;

/// Why a control sheet, a log or an action cannot be used.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SheetError {
    /// No automation has this `entity_id`.
    #[error("no automation-specification of the records has the entity_id '{id}'")]
    Unknown {
        /// The `entity_id`.
        id: String,
    },
    /// An action or an event lacks something, or has it in a wrong form.
    #[error("{place}: {reason}")]
    Unusable {
        /// The action, or the line of the log.
        place: String,
        /// What is wrong.
        reason: String,
    },
}

impl SheetError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Unknown { .. } => "name the entity_id of an automation-specification",
            Self::Unusable { .. } => "correct what the message names, and do nothing until then",
        }
    }
}

/// An automation, the definition that it was made from, and the work that it does.
#[derive(Debug)]
pub struct Sheet<'a> {
    pub(super) records: &'a Records,
    pub(super) record: &'a Record,
    pub(super) definition: Option<&'a Record>,
}

/// Something of an operation: its tool and its name.
pub(super) fn is_operation(one: &Value, other: &Value) -> bool {
    one["tool"] == other["tool"] && one["operation"] == other["operation"]
}

impl<'a> Sheet<'a> {
    /// Finds the automation with this `entity_id`.
    ///
    /// # Errors
    ///
    /// Fails if there is none.
    pub fn find(records: &'a Records, id: &str) -> Result<Self, SheetError> {
        let record = records.by_id(id);
        let record = record.filter(|one| one.kind() == "automation-specification");
        let record = record.ok_or_else(|| SheetError::Unknown { id: id.to_owned() })?;
        let definition = records.by_id(record.text("source_definition_id"));
        let definition = definition.filter(|one| one.kind() == "process-definition");
        Ok(Self {
            records,
            record,
            definition,
        })
    }

    /// Why nothing may be automated with this sheet, although it may say that it is approved.
    pub(super) fn not_ready(&self) -> Option<String> {
        let status = self.record.text("status");
        if !matches!(status, "approved" | "running") {
            return Some(format!("its status is {status}, not approved"));
        }
        let work = self.records.targets(self.record, "automates");
        if work.is_empty() {
            return Some("it automates nothing of these records".to_owned());
        }
        if let Some(one) = work.iter().find(|one| one.text("status") != "confirmed") {
            let (id, status) = (one.name(), one.text("status"));
            return Some(format!("{id} is {status}, not confirmed"));
        }
        let assessments = self.records.targets(self.record, "based-on-assessment");
        let mut against = assessments
            .iter()
            .filter(|one| !matches!(one.text("recommendation"), "automate" | "assist"));
        let one = against.next()?;
        let (id, advice) = (one.name(), one.text("recommendation"));
        Some(format!("its assessment {id} says {advice}"))
    }

    /// Whether the automated work gives this as a result, so that nobody knows it before.
    pub(super) fn is_result(&self, label: &str) -> bool {
        let work = self.records.targets(self.record, "automates");
        let mut outputs = work.into_iter().flat_map(|one| one.list("work_outputs"));
        outputs.any(|one| one["label"].as_str() == Some(label))
    }

    /// The values that a result of the automated work can have, if the process names them.
    pub(super) fn allowed(&self, label: &str) -> Option<&'a Vec<Value>> {
        let work = self.records.targets(self.record, "automates");
        let mut outputs = work.into_iter().flat_map(|one| one.list("work_outputs"));
        let output = outputs.find(|one| one["label"].as_str() == Some(label))?;
        output["allowed_values"].as_array()
    }

    /// The version of the definition now, if it is the one that the sheet was made from.
    pub(super) fn current_version(&self) -> Option<&'a Value> {
        let now = &self.definition?.entity()["definition_version"];
        let from = &self.record.entity()["source_definition_version"];
        (!now.is_null() && shown(now) == shown(from)).then_some(now)
    }

    /// The digest of the content of every record that the automation rests on: the sheet, its
    /// assessment, the work, and the definition with its elements, exceptions and rules. When and how a record was written does not
    /// count, nor does the order of the files.
    pub fn made_from(&self) -> String {
        let mut all = vec![self.record];
        all.extend(self.records.targets(self.record, "based-on-assessment"));
        all.extend(self.records.targets(self.record, "automates"));
        if let Some(definition) = self.definition {
            let parts = Parts::new(self.records, definition);
            all.push(definition);
            all.extend(parts.named);
            all.extend(parts.exceptions.into_iter().map(|(one, _)| one));
            all.extend(parts.rules);
        }
        all.sort_by_key(|one| one.address());
        all.dedup_by_key(|one| one.address());
        let content = all.into_iter().map(|one| {
            let links = &one.data()["relationships"];
            let mut entity = one.entity().clone();
            // An approved automation that starts to run is still the one that was approved
            if one.path == self.record.path && one.text("status") == "running" {
                entity["status"] = json!("approved");
            }
            sorted(&json!([one.address(), entity, links]))
        });
        let content: Value = content.collect();
        format!("sha256:{}", hex(&Sha256::digest(content.to_string())))
    }
}

/// The value with the names of each part in one order.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(parts) => {
            let mut parts: Vec<_> = parts.iter().collect();
            parts.sort_by_key(|(name, _)| *name);
            let parts = parts.into_iter();
            Value::Object(parts.map(|(n, v)| (n.clone(), sorted(v))).collect())
        },
        Value::Array(items) => items.iter().map(sorted).collect(),
        other => other.clone(),
    }
}
