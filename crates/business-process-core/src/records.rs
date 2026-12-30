//! The records of a folder, and the links between them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use crate::CheckError;
use crate::entities::{ENTITY, Entities};

/// The types whose content the rules for a process read. A record in `.mif/entities/` has none of it.
const NEEDS_RECORD: [&str; 13] = [
    "process-definition",
    "process-activity",
    "decision-point",
    "process-event",
    "process-exception",
    "process-rule",
    "process-run",
    "process-measure",
    "work-commitment",
    "evidence-item",
    "source-disagreement",
    "automation-assessment",
    "automation-specification",
];

/// One record: its file, its address, and its front matter.
#[derive(Debug)]
pub struct Record {
    pub(crate) path: String,
    pub(crate) urn: String,
    data: Value,
    /// The place of the file, by which a path in a link is compared.
    place: PathBuf,
    /// The root of the bundle that holds the file.
    pub(crate) root: PathBuf,
}

impl Record {
    /// An entity that no MIF record describes, in the form of a record.
    pub(crate) fn of_entity(path: String, urn: String, data: Value, root: &Path) -> Self {
        Self {
            path,
            urn,
            data,
            place: PathBuf::new(),
            root: root.to_path_buf(),
        }
    }

    /// The `entity` part, or null.
    pub(crate) fn entity(&self) -> &Value {
        &self.data["entity"]
    }

    /// The front matter.
    pub(crate) const fn data(&self) -> &Value {
        &self.data
    }

    /// The reference to the ontology that the record follows, or null.
    pub(crate) fn ontology(&self) -> &Value {
        &self.data["ontology"]
    }

    /// The program or model that made the record, or an empty text.
    pub(crate) fn agent(&self) -> &str {
        let agent = &self.data["provenance"]["agent"];
        agent.as_str().unwrap_or_default()
    }

    /// Whether what the record says still holds: it is not retired, nor replaced.
    pub(crate) fn is_current(&self) -> bool {
        !matches!(self.text("status"), "retired" | "superseded")
    }

    /// A text attribute of the entity, or an empty text.
    pub(crate) fn text(&self, name: &str) -> &str {
        self.entity()[name].as_str().unwrap_or_default()
    }

    /// The types of its links, each once.
    pub(crate) fn link_types(&self) -> BTreeSet<&str> {
        let links = self.data["relationships"].as_array().into_iter().flatten();
        links.filter_map(|link| link["type"].as_str()).collect()
    }

    /// The items of a list attribute of the entity.
    pub(crate) fn list(&self, name: &str) -> &[Value] {
        self.entity()[name].as_array().map_or(&[], Vec::as_slice)
    }

    /// The address in the form in which two addresses are compared: without capitals.
    pub(crate) fn address(&self) -> String {
        self.urn.to_lowercase()
    }

    /// The names that events of an activity have in a log: those of its list, each
    /// one once, or else its own.
    pub(crate) fn log_names(&self) -> Vec<&str> {
        if self.entity()["log_names"].is_array() {
            let listed = self.list("log_names").iter();
            let mut seen = BTreeSet::new();
            let names = listed.filter_map(Value::as_str);
            return names.filter(|name| seen.insert(*name)).collect();
        }
        Some(self.text("name"))
            .filter(|name| !name.is_empty())
            .into_iter()
            .collect()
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
    folder: PathBuf,
    all: Vec<Record>,
    by_urn: BTreeMap<String, usize>,
    by_id: BTreeMap<String, usize>,
    by_place: BTreeMap<PathBuf, usize>,
    entities: Entities,
}

impl Records {
    /// Reads every MIF record below `folder`. A Markdown file without front matter or
    /// without an `id` is no record.
    ///
    /// # Errors
    ///
    /// Fails if a file cannot be read, or if there is no record at all.
    pub fn read(folder: &Path) -> Result<Self, CheckError> {
        let here = folder.canonicalize().map_err(|source| CheckError::Read {
            path: folder.display().to_string(),
            source,
        })?;
        let mut files = Vec::new();
        collect(folder, &mut files)?;
        files.sort();
        let mut all = Vec::new();
        for file in files {
            let place = here.join(file.strip_prefix(folder).unwrap_or(&file));
            all.extend(read_record(&file, place, &here)?);
        }
        if all.is_empty() {
            return Err(CheckError::NoRecords {
                folder: folder.display().to_string(),
            });
        }
        let shown = |file: &Path| {
            let inside = file.strip_prefix(&here).map(|rest| folder.join(rest));
            inside.map_or_else(|_| file.display().to_string(), |f| f.display().to_string())
        };
        let entities = Entities::read(&all, shown)?;
        let index = |key: fn(&Record) -> &str| {
            all.iter()
                .enumerate()
                .map(|(i, r)| (key(r).to_owned(), i))
                .collect()
        };
        Ok(Self {
            folder: folder.to_path_buf(),
            by_urn: (all.iter().enumerate())
                .map(|(i, r)| (r.address(), i))
                .collect(),
            by_id: index(Record::id),
            by_place: (all.iter().enumerate())
                .map(|(i, r)| (r.place.clone(), i))
                .collect(),
            entities,
            all,
        })
    }

    /// The folder that they were read from.
    pub(crate) fn folder(&self) -> &Path {
        &self.folder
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

    /// What has this `entity_id`: a record, or else a role that no MIF record describes.
    pub(crate) fn by_id_or_role(&self, id: &str) -> Option<&Record> {
        self.by_id(id).or_else(|| self.entities.role(id))
    }

    /// The record that `target` names in a link of `from`: by address, by the identifier of the
    /// entity that it describes, or by a path from the root of the bundle or from the folder of `from` (section 5.3 of the MIF specification).
    /// A path is compared as it is written: capitals count, and linked folders are not followed.
    pub(crate) fn follow(&self, from: &Record, target: &str) -> Option<&Record> {
        if target.starts_with(ENTITY) {
            return self.entities.find(&from.root, target, &self.all);
        }
        let address = target.to_lowercase();
        let from_root = target.strip_prefix('/');
        let index = if address.starts_with("urn:mif:") {
            self.by_urn.get(&address)
        } else {
            let start = from_root.map_or_else(|| from.place.parent(), |_| Some(&from.root));
            let place = start?.join(target.trim_start_matches('/'));
            self.by_place.get(&without_dots(&place))
        };
        index.and_then(|&i| self.all.get(i))
    }

    /// The files of the set that claim this entity.
    pub(crate) fn claiming(&self, urn: &str) -> Vec<&str> {
        self.entities.claiming(urn, &self.all)
    }

    /// The roles of the set that no MIF record describes.
    pub(crate) fn roles(&self) -> impl Iterator<Item = &Record> {
        self.entities.roles()
    }

    /// What is wrong with the entities of the set.
    pub(crate) fn entity_problems(&self) -> &[String] {
        &self.entities.problems
    }

    /// The links of `record` that lead nowhere: to no record or entity of the set, or without a target.
    /// A link to an entity without a record counts too, if a process needs the record.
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
        let reports = fine.iter().filter_map(|(link, target)| {
            let Some(end) = self.follow(record, target) else {
                return Some(format!("{link}: target {target} is not in the set"));
            };
            let kind = end.kind();
            let bare = NEEDS_RECORD.contains(&kind) && self.entities.is_other(end);
            bare.then(|| {
                format!(
                    "{link}: target {target} is only an entity, but a {kind} needs a MIF record"
                )
            })
        });
        wrong.into_iter().chain(reports).collect()
    }

    /// A name that no other record has: the usual one, or the file where that is repeated.
    pub(crate) fn label<'a>(&self, record: &'a Record) -> &'a str {
        let last = if record.id().is_empty() {
            self.follow(record, &record.urn)
        } else {
            self.by_id(record.id())
        };
        let only = last.is_some_and(|r| r.path == record.path);
        if only { record.name() } else { &record.path }
    }

    /// The records as JSON, for a program that checks more. In `records`, for each one its `path`,
    /// its front matter as `data`, and in `targets` the file that each link leads to, or null. In
    /// `entities`, those that no MIF record describes: the `path` that a target gives, the `id`
    /// and the `type`. If several files claim one, its path is its id, and its type is null.
    /// `problems` says what is wrong with the entities.
    pub fn to_json(&self) -> Value {
        let one = |record: &Record| {
            let links = record.data["relationships"].as_array();
            let to = |link: &Value| self.follow(record, link["target"].as_str()?);
            let targets = links
                .into_iter()
                .flatten()
                .map(|link| to(link).map(|r| &r.path));
            json!({
                "path": record.path,
                "data": record.data,
                "targets": targets.collect::<Vec<_>>(),
            })
        };
        let records: Value = self.all.iter().map(one).collect();
        json!({
            "records": records,
            "entities": self.entities.to_json(),
            "problems": self.entities.problems,
        })
    }

    /// Whether a link of one of these types leads to nothing that the folder has.
    pub(crate) fn is_cut(&self, from: &Record, types: &[&str]) -> bool {
        let links = from.data["relationships"].as_array().into_iter().flatten();
        let mut links = links.filter(|link| {
            let kind = link["type"].as_str();
            kind.is_some_and(|kind| types.contains(&kind))
        });
        links.any(|link| {
            let target = link["target"].as_str();
            target
                .and_then(|target| self.follow(from, target))
                .is_none()
        })
    }

    /// The links of `from` that lead to a record or an entity, each with its type. [`Records::missing`] names the others.
    pub(crate) fn links<'a>(
        &'a self,
        from: &'a Record,
    ) -> impl Iterator<Item = (&'a str, &'a Record)> {
        let links = from.data["relationships"].as_array().into_iter().flatten();
        links.filter_map(|link| {
            Some((
                link["type"].as_str()?,
                self.follow(from, link["target"].as_str()?)?,
            ))
        })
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

fn read_record(file: &Path, place: PathBuf, folder: &Path) -> Result<Option<Record>, CheckError> {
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
    if merges(&data) {
        return Err(CheckError::Merge { path });
    }
    let urn = match data.get("id") {
        None => return Ok(None),
        Some(Value::String(id)) => format!("urn:mif:{id}"),
        Some(_) => return Err(CheckError::Id { path }),
    };
    let root = place
        .ancestors()
        .skip(1)
        .find(|above| above.join(".mif").is_dir());
    let root = root.unwrap_or(folder).to_path_buf();
    Ok(Some(Record {
        path,
        urn,
        data,
        place,
        root,
    }))
}

/// The text without blank characters around it: the ones that Python's `strip` takes off, so that
/// both checkers see the same.
pub(crate) fn without_blanks(text: &str) -> &str {
    text.trim_matches(is_blank)
}

/// Whether Python too takes the character for a blank one.
pub(crate) fn is_blank(letter: char) -> bool {
    letter.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&letter)
}

/// Whether a part has the name `<<`. It is kept as a name, so what it stands for would go unchecked.
fn merges(data: &Value) -> bool {
    match data {
        Value::Object(parts) => parts.contains_key("<<") || parts.values().any(merges),
        Value::Array(parts) => parts.iter().any(merges),
        _ => false,
    }
}

/// A path without `.` and `..`, read as in a link: nothing on the disk is looked up.
fn without_dots(path: &Path) -> PathBuf {
    let mut found = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {},
            Component::ParentDir => {
                found.pop();
            },
            other => found.push(other),
        }
    }
    found
}
