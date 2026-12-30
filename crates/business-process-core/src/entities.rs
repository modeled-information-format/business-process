//! The entities that links can lead to (section 7.4 of the MIF specification).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::CheckError;
use crate::records::{Record, is_blank, without_blanks};

/// How the identifier of an entity starts.
pub(crate) const ENTITY: &str = "urn:mif:entity:";

/// What a link to an entity leads to.
#[derive(Debug)]
enum End {
    /// The MIF record that describes the entity, by its place in the list of records.
    Described(usize),
    /// An entity without such a record, by its place in `Entities::others`.
    Other(usize),
}

/// The entities of each bundle, by its root and the identifier.
#[derive(Debug, Default)]
pub(crate) struct Entities {
    ends: BTreeMap<(PathBuf, String), End>,
    /// The entities that no MIF record describes, in the form of one. One that several files claim
    /// has no type, and its identifier in place of a file.
    others: Vec<Record>,
    /// Files that cannot be used, and entities that several files claim.
    pub(crate) problems: Vec<String>,
}

impl Entities {
    /// Finds the entities of the bundles that hold `records`. `shown` writes a file as in a message.
    pub(crate) fn read(
        records: &[Record],
        shown: impl Fn(&Path) -> String,
    ) -> Result<Self, CheckError> {
        let mut found = Self::default();
        let mut claims: BTreeMap<(PathBuf, String), Vec<(String, End)>> = BTreeMap::new();
        let (mut roots, mut files) = (BTreeSet::new(), BTreeSet::new());
        for root in records.iter().map(|record| &record.root) {
            if roots.insert(root) {
                collect(&root.join(".mif/entities"), root, &shown, &mut files)?;
            }
        }
        for (root, file) in files {
            let path = shown(&file);
            let Some((kind, id, name)) = read_entity(&file) else {
                found.problems.push(format!("{path}: is not used, because the record of an entity is YAML with an id and a type, both text"));
                continue;
            };
            let urn = format!("{ENTITY}{kind}:{id}");
            let end = End::Other(found.others.len());
            let data = json!({"entity": {"entity_type": kind, "name": name}});
            let entity = Record::of_entity(path.clone(), urn.clone(), data, &root);
            found.others.push(entity);
            claims.entry((root, urn)).or_default().push((path, end));
        }
        for (at, record) in records.iter().enumerate() {
            if let Some(urn) = described(record) {
                let claim = (record.path.clone(), End::Described(at));
                let key = (record.root.clone(), urn);
                claims.entry(key).or_default().push(claim);
            }
        }
        for ((root, urn), mut by) in claims {
            if by.len() > 1 {
                let mut files: Vec<_> = by.into_iter().map(|(path, _)| path).collect();
                files.sort();
                let files = files.join(", ");
                found.problems.push(format!(
                    "{urn}: several files claim this entity, so a link to it leads to none of them: {files}"
                ));
                let end = End::Other(found.others.len());
                let entity = Record::of_entity(urn.clone(), urn.clone(), json!({}), &root);
                found.others.push(entity);
                found.ends.insert((root, urn), end);
            } else if let Some((_, end)) = by.pop() {
                found.ends.insert((root, urn), end);
            }
        }
        Ok(found)
    }

    /// The entity with this identifier in the bundle with this root.
    pub(crate) fn find<'a>(
        &'a self,
        root: &Path,
        urn: &str,
        records: &'a [Record],
    ) -> Option<&'a Record> {
        match self.ends.get(&(root.to_path_buf(), urn.to_owned()))? {
            End::Described(at) => records.get(*at),
            End::Other(at) => self.others.get(*at),
        }
    }

    /// The files that claim this entity, in any bundle.
    pub(crate) fn claiming<'a>(&'a self, urn: &str, records: &'a [Record]) -> Vec<&'a str> {
        let described = (records.iter()).filter(|r| described(r).as_deref() == Some(urn));
        let others = self.others.iter().filter(|r| r.urn == urn && r.path != urn);
        described.chain(others).map(|r| r.path.as_str()).collect()
    }

    /// The role with this id, of whatever bundle, that no MIF record describes. One that several
    /// files claim is none.
    pub(crate) fn role(&self, id: &str) -> Option<&Record> {
        let urn = format!("{ENTITY}role:{id}");
        let named = || self.others.iter().filter(|one| one.urn == urn);
        let is_claimed_twice = named().any(|one| one.kind().is_empty());
        named().next().filter(|_| !is_claimed_twice)
    }

    /// The roles that no MIF record describes, without those that several files claim.
    pub(crate) fn roles(&self) -> impl Iterator<Item = &Record> {
        let start = format!("{ENTITY}role:");
        self.others.iter().filter(move |one| {
            let id = one.urn.strip_prefix(&start);
            let found = id.and_then(|id| self.role(id));
            found.is_some_and(|found| std::ptr::eq(found, *one))
        })
    }

    /// Whether this is an entity that no MIF record describes.
    pub(crate) fn is_other(&self, record: &Record) -> bool {
        self.others.iter().any(|one| std::ptr::eq(one, record))
    }

    /// The entities that no MIF record describes: what a link to one gives as its target, and the type,
    /// which is null if several files claim the entity.
    pub(crate) fn to_json(&self) -> Value {
        let one =
            |r: &Record| json!({"path": r.path, "id": r.urn, "type": r.entity()["entity_type"]});
        self.others.iter().map(one).collect()
    }
}

/// The identifier of the entity that a MIF record describes, from the full or the short `entity_id`.
fn described(record: &Record) -> Option<String> {
    let id = without_blanks(record.id());
    if id.starts_with("urn:") || id.contains("://") {
        return id.starts_with(ENTITY).then(|| id.to_owned());
    }
    let kind = without_blanks(record.kind());
    (!id.is_empty() && !kind.is_empty()).then(|| format!("{ENTITY}{}:{id}", token(kind)))
}

/// The type, as an identifier writes it, the id, and the name in the file of an entity. Without a
/// name, its id is the name.
fn read_entity(file: &Path) -> Option<(String, String, String)> {
    let text = std::fs::read_to_string(file).ok()?;
    let data: Value = serde_norway::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let part = |name| {
        let text = without_blanks(data.get(name)?.as_str()?);
        (!text.is_empty()).then(|| text.to_owned())
    };
    let id = part("id")?;
    let name = part("name").unwrap_or_else(|| id.clone());
    Some((token(&part("type")?), id, name))
}

/// An entity type in lowercase with hyphens: `BoardGame` is `board-game` (section 7.1 of the MIF
/// specification).
pub(crate) fn token(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut found = String::new();
    let mut before = None;
    for (at, &letter) in letters.iter().enumerate() {
        if letter == '_' || is_blank(letter) {
            if !before.is_some_and(|b| b == '_' || is_blank(b)) {
                found.push('-');
            }
        } else {
            let next_is_small = letters.get(at + 1).is_some_and(char::is_ascii_lowercase);
            let starts_word = before.is_some_and(|b: char| {
                b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || (b.is_ascii_uppercase() && next_is_small)
            });
            if letter.is_ascii_uppercase() && starts_word {
                found.push('-');
            }
            found.push(letter);
        }
        before = Some(letter);
    }
    found.to_lowercase()
}

/// The YAML files below a folder that are in the bundle, each once with the root of the bundle, whatever links lead to it. There may be no folder.
fn collect(
    folder: &Path,
    root: &Path,
    shown: &impl Fn(&Path) -> String,
    files: &mut BTreeSet<(PathBuf, PathBuf)>,
) -> Result<(), CheckError> {
    if !folder.is_dir() {
        return Ok(());
    }
    let failed = |source| CheckError::Read {
        path: shown(folder),
        source,
    };
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let path = entry.path();
        if entry.file_type().map_err(failed)?.is_dir() {
            collect(&path, root, shown, files)?;
        } else if path
            .extension()
            .is_some_and(|end| end == "yaml" || end == "yml")
        {
            let place = path.canonicalize().ok();
            let place = place.filter(|place| place.is_file() && place.starts_with(root));
            files.extend(place.map(|place| (root.to_path_buf(), place)));
        }
    }
    Ok(())
}
