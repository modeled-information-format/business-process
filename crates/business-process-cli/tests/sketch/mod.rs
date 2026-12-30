//! Writes records that a fixture only sketches: each by its type, its fields, and its links by
//! `entity_id`.

use std::path::Path;

use serde_json::{Map, Value, json};

const LINKS: [&str; 14] = [
    "activity-performed-by",
    "consumes-information",
    "decided-by",
    "decomposed-as",
    "disputes",
    "exception-of",
    "followed-by",
    "governs-work",
    "handled-by-activity",
    "has-element",
    "process-owned-by",
    "produces-information",
    "run-of",
    "supported-by-system",
];

/// Writes the records into a new folder. `is_turned` turns the order of the files.
pub fn write(folder: &Path, records: &Map<String, Value>, is_turned: bool) {
    let _ = std::fs::remove_dir_all(folder);
    // A bundle of its own. Else the records of all tests would count as one set
    std::fs::create_dir_all(folder.join(".mif")).unwrap();
    std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
    for (place, (id, record)) in records.iter().enumerate() {
        let place = if is_turned { 99 - place } else { place };
        let file = folder.join(format!("{place:02}-{id}.md"));
        std::fs::write(file, format!("---\n{}\n---\n", front(id, record))).unwrap();
    }
}

/// The front matter of a record.
fn front(id: &str, record: &Value) -> Value {
    let mut entity = json!({"entity_id": id, "name": id});
    let mut links = Vec::new();
    for (name, value) in record.as_object().unwrap() {
        if LINKS.contains(&name.as_str()) {
            let to = value.as_array().unwrap().iter();
            let to = to.map(|to| format!("urn:mif:{}", to.as_str().unwrap()));
            links.extend(to.map(|to| json!({"type": name, "target": to})));
        } else if name == "type" {
            entity["entity_type"] = value.clone();
        } else {
            entity[name] = value.clone();
        }
    }
    json!({"id": id, "entity": entity, "relationships": links})
}
