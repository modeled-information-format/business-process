//! Copies of the supplier invoice example with other values in some records.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// The example as it is.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/supplier-invoice")
}

/// The ontologies of this repository.
pub fn ontologies() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.mif/ontologies")
}

/// Copies the example into a new folder. Each of `changes` is the name of a file and fields for its entity.
pub fn copy(folder: &Path, changes: &[(&str, &Map<String, Value>)]) {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).unwrap();
    for file in std::fs::read_dir(root()).unwrap() {
        let path = file.unwrap().path();
        let mut text = std::fs::read_to_string(&path).unwrap();
        for (_, fields) in changes
            .iter()
            .filter(|(name, _)| path.file_stem().unwrap() == *name)
        {
            text = changed(&text, fields);
        }
        std::fs::write(folder.join(path.file_name().unwrap()), text).unwrap();
    }
}

/// The front matter of a record without some fields of its entity, and with these instead, written
/// as JSON, which YAML can hold.
pub fn changed(text: &str, changes: &Map<String, Value>) -> String {
    let (_, front) = text.split_once("---\n").unwrap();
    let (front, _) = front.split_once("\n---\n").unwrap();
    let mut lines: Vec<String> = Vec::new();
    let mut is_dropped = false;
    for line in front.lines() {
        let is_deeper = line.starts_with("   ") || line.starts_with("  -");
        if !is_deeper {
            let name = line.trim().split(':').next().unwrap();
            is_dropped = line.starts_with(' ') && changes.contains_key(name);
        }
        if !is_dropped {
            lines.push(line.to_owned());
        }
        if line == "entity:" {
            let new = changes.iter();
            lines.extend(new.map(|(name, value)| format!("  {name}: {value}")));
        }
    }
    format!("---\n{}\n---\n", lines.join("\n"))
}
