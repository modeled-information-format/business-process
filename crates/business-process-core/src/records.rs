//! The records of a folder, and the links between them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::CheckError;

/// One record: its file, its address, and its front matter.
#[derive(Debug)]
pub struct Record {
    pub(crate) path: String,
    pub(crate) urn: String,
    data: Value,
    /// The file without links in its path, by which a path in a link is compared.
    file: PathBuf,
    /// The root of the bundle that holds the file.
    root: PathBuf,
}

impl Record {
    /// The `entity` part, or null.
    pub(crate) fn entity(&self) -> &Value {
        &self.data["entity"]
    }

    /// A text attribute of the entity, or an empty text.
    pub(crate) fn text(&self, name: &str) -> &str {
        self.entity()[name].as_str().unwrap_or_default()
    }

    /// The items of a list attribute of the entity.
    pub(crate) fn list(&self, name: &str) -> &[Value] {
        self.entity()[name].as_array().map_or(&[], Vec::as_slice)
    }

    pub(crate) fn kind(&self) -> &str {
        self.text("entity_type")
    }

    pub(crate) fn id(&self) -> &str {
        self.text("entity_id")
    }

    /// The `entity_id`, or the address of a record without one.
    pub(crate) fn name(&self) -> &str {
        if self.id().is_empty() {
            &self.urn
        } else {
            self.id()
        }
    }
}

/// The records of a folder and its subfolders, in the order of their paths.
#[derive(Debug)]
pub struct Records {
    all: Vec<Record>,
    by_urn: BTreeMap<String, usize>,
    by_id: BTreeMap<String, usize>,
    by_file: BTreeMap<PathBuf, usize>,
}

impl Records {
    /// Reads every MIF record below `folder`. A Markdown file without front matter or
    /// without an `id` is no record.
    ///
    /// # Errors
    ///
    /// Fails if a file cannot be read, or if there is no record at all.
    pub fn read(folder: &Path) -> Result<Self, CheckError> {
        let mut files = Vec::new();
        collect(folder, &mut files)?;
        files.sort();
        let mut all = Vec::new();
        for file in files {
            all.extend(read_record(&file, folder)?);
        }
        if all.is_empty() {
            return Err(CheckError::NoRecords {
                folder: folder.display().to_string(),
            });
        }
        let index = |key: fn(&Record) -> &str| {
            all.iter()
                .enumerate()
                .map(|(i, r)| (key(r).to_owned(), i))
                .collect()
        };
        Ok(Self {
            by_urn: index(|r| &r.urn),
            by_id: index(Record::id),
            by_file: (all.iter().enumerate())
                .map(|(i, r)| (r.file.clone(), i))
                .collect(),
            all,
        })
    }

    /// How many records there are.
    pub const fn len(&self) -> usize {
        self.all.len()
    }

    /// Whether there is no record. [`Records::read`] never returns such a set.
    pub const fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Record> {
        self.all.iter()
    }

    /// The record with this `entity_id`. No record has an empty one.
    pub(crate) fn by_id(&self, id: &str) -> Option<&Record> {
        let found = self.by_id.get(id).filter(|_| !id.is_empty());
        found.and_then(|&i| self.all.get(i))
    }

    /// The record that `target` names in a link of `from`: by address, or by a path from the
    /// root of the bundle or from the folder of `from` (section 5.3 of the MIF specification).
    fn follow(&self, from: &Record, target: &str) -> Option<&Record> {
        let address = target.to_lowercase();
        let index = if address.starts_with("urn:mif:") {
            self.by_urn.get(&address)
        } else {
            let start = if target.starts_with('/') {
                &from.root
            } else {
                from.file.parent()?
            };
            let place = start.join(target.trim_start_matches('/'));
            self.by_file.get(&place.canonicalize().ok()?)
        };
        index.and_then(|&i| self.all.get(i))
    }

    /// The links of `record` that lead nowhere: to no record of the set, or without a target.
    pub(crate) fn missing(&self, record: &Record) -> Vec<String> {
        let links = match &record.data["relationships"] {
            Value::Null => return Vec::new(),
            Value::Array(links) => links.as_slice(),
            _ => &[Value::Null],
        };
        let named = |l: &Value, name| {
            l[name]
                .as_str()
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
        };
        let ends = |l: &Value| Some((named(l, "type")?, named(l, "target")?));
        let fine: Vec<_> = links.iter().filter_map(ends).collect();
        let wrong = (fine.len() < links.len())
            .then(|| "has a relationship without a type and a target".to_owned());
        let absent = fine
            .iter()
            .filter(|(_, target)| self.follow(record, target).is_none());
        let reports =
            absent.map(|(link, target)| format!("{link}: target {target} is not in the set"));
        wrong.into_iter().chain(reports).collect()
    }

    /// A name that no other record has: the `entity_id`, or the file where it is repeated.
    pub(crate) fn label<'a>(&self, record: &'a Record) -> &'a str {
        let same = self
            .by_id(record.id())
            .is_some_and(|r| r.path == record.path);
        if same || record.id().is_empty() {
            record.name()
        } else {
            &record.path
        }
    }

    /// The records that `from` links to by `link`. [`Records::missing`] names the others.
    pub(crate) fn targets(&self, from: &Record, link: &str) -> Vec<&Record> {
        let links = from.data["relationships"].as_array();
        links
            .into_iter()
            .flatten()
            .filter(|l| l["type"].as_str() == Some(link))
            .filter_map(|l| self.follow(from, l["target"].as_str()?))
            .collect()
    }
}

fn collect(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), CheckError> {
    let failed = |source| CheckError::Read {
        path: folder.display().to_string(),
        source,
    };
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let path = entry.path();
        if entry.file_type().map_err(failed)?.is_dir() {
            collect(&path, files)?;
        } else if path.to_string_lossy().ends_with(".md") {
            files.push(path);
        }
    }
    Ok(())
}

fn read_record(file: &Path, folder: &Path) -> Result<Option<Record>, CheckError> {
    let path = file.display().to_string();
    let text = std::fs::read_to_string(file).map_err(|source| CheckError::Read {
        path: path.clone(),
        source,
    })?;
    if !mif_frontmatter::opens_with_frontmatter(text.as_bytes()) {
        return Ok(None);
    }
    let (front, _) =
        mif_frontmatter::parse_markdown(&text).map_err(|source| CheckError::FrontMatter {
            path: path.clone(),
            source: Box::new(source),
        })?;
    let not_data = |source| CheckError::Data {
        path: path.clone(),
        source,
    };
    let written = serde_json::to_string(&front).map_err(not_data)?;
    let data = serde_json::to_value(front).map_err(not_data)?;
    let kept = serde_json::to_string(&data).map_err(not_data)?;
    // In JSON the names 1 and '1' are the same, and only one value of the two is kept.
    if kept != written {
        return Err(CheckError::Repeated { path });
    }
    let urn = match data.get("id") {
        None => return Ok(None),
        Some(Value::String(id)) => format!("urn:mif:{id}").to_lowercase(),
        Some(_) => return Err(CheckError::Id { path }),
    };
    let unread = |source| CheckError::Read {
        path: path.clone(),
        source,
    };
    let file = file.canonicalize().map_err(unread)?;
    let folder = folder.canonicalize().map_err(unread)?;
    let root = file
        .ancestors()
        .skip(1)
        .find(|place| place.join(".mif").is_dir());
    let root = root.unwrap_or(&folder).to_path_buf();
    Ok(Some(Record {
        path,
        urn,
        data,
        file,
        root,
    }))
}
