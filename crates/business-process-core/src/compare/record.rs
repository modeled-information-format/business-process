//! Disagreements as MIF records.

use jiff::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{CompareError, Comparison, Difference};
use crate::Records;
use crate::log::hex;
use crate::log::record::{plain, uuid, yaml};
use crate::records::Record;

/// Why the sources may differ, as far as the records say it.
pub(super) fn cause(records: &Records, first: &Record, one: &Difference<'_>) -> &'static str {
    let is_variant_of = |of: &Record, to: &Record| {
        let of = records.targets(of, "variant-of");
        of.iter().any(|one| one.path == to.path)
    };
    let mut others = one.they_say.iter().map(|(source, _)| *source);
    if others.all(|other| is_variant_of(other, first) || is_variant_of(first, other)) {
        return "variant";
    }
    // An exception of the people who do the work says nothing about a program
    if one.of_automation() {
        return "unknown";
    }
    let elements = one.elements();
    let is_element = |record: &Record| elements.iter().any(|one| one.path == record.path);
    let is_near = |exception: &Record| {
        let of = records.targets(exception, "exception-of");
        is_element(exception) || of.iter().any(|one| is_element(one))
    };
    let mut workarounds = records.iter().filter(|one| {
        one.kind() == "process-exception" && one.text("exception_kind") == "workaround"
    });
    if workarounds.any(is_near) {
        "workaround"
    } else {
        "unknown"
    }
}

/// What tells a difference apart from every other one, and does not change while it is there.
pub(super) fn digest_of(first: &Record, one: &Difference<'_>) -> Value {
    let ours: Vec<&str> = one.ours.iter().map(|one| one.urn.as_str()).collect();
    json!([one.kind, one.topic, first.urn, ours])
}

impl Comparison<'_> {
    /// The new disagreements as `source-disagreement` records, each with its `entity_id`. The same
    /// difference always gives the same `id`.
    ///
    /// # Errors
    ///
    /// Fails if one of the records has such an `entity_id` already.
    pub fn to_records(
        &self,
        records: &Records,
        created: Timestamp,
    ) -> Result<Vec<(String, String)>, CompareError> {
        let created = created.to_string();
        let all = self.new.iter().zip(&self.causes);
        all.map(|(one, cause)| {
            let source = digest_of(self.first, one);
            let digits = hex(&Sha256::digest(source.to_string()));
            let id = format!("DIS-{}", digits.get(..8).unwrap_or_default());
            if records.by_id(&id).is_some() {
                return Err(CompareError::Taken { id });
            }
            let text = self.record(one, cause, [&id, &uuid(&source)], &created);
            Ok((id, text))
        })
        .collect()
    }

    fn record(
        &self,
        one: &Difference<'_>,
        cause: &str,
        [entity_id, id]: [&str; 2],
        created: &str,
    ) -> String {
        let about = format!(
            "{} sources of the process {} do not agree.",
            one.they_say.len() + 1,
            self.first.text("name")
        );
        let links: Vec<(&str, &Record)> = (one.elements().into_iter())
            .map(|element| ("disputes", element))
            .chain((one.evidence().into_iter()).map(|behind| ("evidenced-by", behind)))
            .collect();
        let claims = one.claims();
        let claims = claims.map(|c| json!({"claim": c.text, "evidence_id": c.evidence.name()}));
        let relationships = links.iter();
        let relationships = relationships.map(|(link, to)| json!({"type": link, "target": to.urn}));
        let mut front = json!({
            "id": id,
            "type": "episodic",
            "created": created,
            "modified": created,
            "title": one.name,
            "summary": about,
            "namespace": "_episodic/disagreements",
            "ontology": self.first.ontology(),
            "entity": {
                "name": one.name,
                "entity_type": "source-disagreement",
                "entity_id": entity_id,
                "claims": claims.collect::<Value>(),
                "disagreement_kind": one.kind,
                "suspected_cause": cause,
                "resolution_state": "open",
            },
            "relationships": relationships.collect::<Value>(),
            "temporal": {"validFrom": created, "recordedAt": created},
            "provenance": {
                "sourceType": "system_generated",
                "sourceRef": self.first.urn,
                "agent": concat!("business-process ", env!("CARGO_PKG_VERSION")),
            },
        });
        if let Some(parts) = front.as_object_mut() {
            parts.retain(|_, value| !value.is_null());
        }
        let mut record = "---".to_owned();
        yaml(&front, "\n", &mut record);
        let head = [
            "\n---\n\n# ",
            &plain(&one.name),
            "\n\n",
            &plain(&about),
            "\n\n",
        ];
        record.extend(head);
        for claim in one.claims() {
            let evidence = plain(claim.evidence.name());
            record.extend(["- ", &plain(&claim.text), " (", &evidence, ")\n"]);
        }
        record.push_str("\n## Relationships\n\n");
        for (link, to) in links {
            let name = Some(to.text("name")).filter(|name| !name.is_empty());
            let name = plain(name.unwrap_or_else(|| to.name()));
            record.extend(["- ", link, " [", &name, "](", &to.urn, ")\n"]);
        }
        record
    }
}
