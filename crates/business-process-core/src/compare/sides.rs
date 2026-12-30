//! The definitions that are compared, and which records of two of them are the same.

use std::collections::{BTreeMap, BTreeSet};

use super::{Claim, CompareError, Comparing, Said, by_name, named, plain, quoted};
use crate::Records;
use crate::log::flow::Order;
use crate::parts::Parts;
use crate::records::{Record, without_blanks};

/// The groups in which records that have no match are looked at together.
pub(super) const GROUPS: [&[&str]; 3] = [
    &["process-activity", "decision-point", "process-exception"],
    &["process-event"],
    &["process-rule"],
];

/// What does work, and can be the same under two names.
pub(super) const PERFORMERS: [&str; 4] = ["role", "organization-unit", "component", "technology"];

/// What the extraction skill writes where the sources name nobody.
const NOT_STATED: &str = "not stated in the sources";

/// Whether a role or system only stands in for one that no source names.
pub(crate) fn names_nobody(record: &Record) -> bool {
    let name = plain(record.text("name"));
    name.is_empty() || name == NOT_STATED
}

/// One definition with what belongs to it.
pub(super) struct Side<'a> {
    pub(super) definition: &'a Record,
    /// Its records that are compared, by their names.
    pub(super) parts: Vec<&'a Record>,
    /// Those that are not.
    pub(super) left: Vec<&'a Record>,
    /// Those that no longer hold.
    pub(super) past: Vec<&'a Record>,
    /// The order of its steps, if it has one.
    pub(super) order: Option<Order<'a>>,
    /// Everybody that it names for some work, as they are compared.
    known: BTreeSet<String>,
}

impl<'a> Side<'a> {
    pub(super) fn new(records: &'a Records, definition: &'a Record) -> Self {
        let Parts {
            named,
            exceptions,
            rules,
            past,
        } = Parts::new(records, definition);
        let all = named
            .into_iter()
            .chain(exceptions.into_iter().map(|(one, _)| one));
        let (all, old): (Vec<&Record>, Vec<&Record>) =
            all.chain(rules).partition(|one| one.is_current());
        let (parts, left): (Vec<&Record>, Vec<&Record>) =
            all.into_iter().partition(|one| is_compared(one));
        let parts = by_name(parts.into_iter());
        let is_ordered = matches!(definition.text("flow_style"), "" | "ordered");
        let work = ["activity-performed-by", "decided-by"];
        let known = (parts.iter())
            .flat_map(|part| work.iter().flat_map(|link| records.targets(part, link)))
            .chain(records.targets(definition, "process-owned-by"))
            .map(|one| plain(one.text("name")))
            .collect();
        Self {
            definition,
            parts,
            left,
            past: past.into_iter().chain(old).collect(),
            order: is_ordered.then(|| Order::new(records)),
            known,
        }
    }

    /// The definition as a person reads it: its name, and its `entity_id`.
    pub(super) fn title(&self) -> String {
        let name = self.definition.text("name");
        format!("{name} ({})", self.definition.name())
    }

    fn has(&self, record: &Record) -> bool {
        self.parts.iter().any(|part| part.path == record.path)
    }
}

/// Whether two sources can be expected to state a record of this kind. A source seldom states a join,
/// or that all ways are taken.
fn is_compared(record: &Record) -> bool {
    let is_choice = || {
        record.text("direction") != "join"
            && !matches!(record.text("gateway_kind"), "parallel" | "inclusive")
    };
    GROUPS.iter().any(|kinds| kinds.contains(&record.kind()))
        && (record.kind() != "decision-point" || is_choice())
}

pub(super) fn first<'a>(
    records: &'a Records,
    id: Option<&str>,
) -> Result<&'a Record, CompareError> {
    definition(records, id).map_err(|known| CompareError::Process { known })
}

/// The definition with this `entity_id`, or the only one. If that is not clear, the definitions that
/// the records hold.
pub(crate) fn definition<'a>(records: &'a Records, id: Option<&str>) -> Result<&'a Record, String> {
    let all: Vec<&Record> = definitions(records);
    let mut named = all.iter().filter(|r| id.is_none_or(|id| r.id() == id));
    match (named.next(), named.next()) {
        (Some(first), None) => Ok(first),
        _ if all.is_empty() => Err("no process definition".to_owned()),
        _ => Err(all.iter().map(|r| r.name()).collect::<Vec<_>>().join(", ")),
    }
}

pub(super) fn definitions(records: &Records) -> Vec<&Record> {
    by_name(records.iter().filter(|r| r.kind() == "process-definition"))
}

/// The definitions to hold against the first one.
pub(super) fn others<'a>(
    records: &'a Records,
    first: &Record,
    with: &[String],
) -> Result<Vec<&'a Record>, CompareError> {
    let all = definitions(records);
    if with.is_empty() {
        let key = first.text("process_key");
        let is_other = |one: &&Record| {
            one.path != first.path
                && !key.is_empty()
                && one.text("process_key") == key
                && one.text("model_state") != "to-be"
                && one.text("status") != "retired"
        };
        return Ok(all.into_iter().filter(is_other).collect());
    }
    let wrong = |id: &str, reason| {
        Err(CompareError::With {
            id: id.to_owned(),
            reason,
        })
    };
    let mut found: Vec<&Record> = Vec::new();
    for id in with {
        match all.iter().find(|one| one.id() == id) {
            None => return wrong(id, "no definition has this entity_id"),
            Some(one) if one.path == first.path => return wrong(id, "it is the first definition"),
            Some(one) => found.push(one),
        }
    }
    Ok(by_name(found.into_iter()))
}

/// Whether each pair names two records that can be the same.
pub(super) fn check_pairs(
    records: &Records,
    pairs: &[(String, String)],
    ours: &Side<'_>,
    theirs: &[Side<'_>],
) -> Result<(), CompareError> {
    let mut seen = BTreeSet::new();
    for (one, other) in pairs {
        if let Some(reason) = wrong_pair(records, [one, other], ours, theirs, &mut seen) {
            return Err(CompareError::Same {
                one: one.clone(),
                other: other.clone(),
                reason,
            });
        }
    }
    Ok(())
}

/// Why two records cannot be the same. `seen` has the elements of the pairs before, by the definition
/// that they were matched with.
fn wrong_pair<'a>(
    records: &'a Records,
    [one, other]: [&str; 2],
    ours: &Side<'_>,
    theirs: &'a [Side<'_>],
    seen: &mut BTreeSet<(&'a str, &'a str)>,
) -> Option<&'static str> {
    let (Some(one), Some(other)) = (records.by_id(one), records.by_id(other)) else {
        return Some("no record has one of the two as its entity_id");
    };
    if PERFORMERS.contains(&one.kind()) && PERFORMERS.contains(&other.kind()) {
        return None;
    }
    if one.kind() != other.kind() {
        return Some("they have different types");
    }
    let (one, other) = if ours.has(one) {
        (one, other)
    } else {
        (other, one)
    };
    let sides: Vec<&Side<'_>> = theirs.iter().filter(|side| side.has(other)).collect();
    if sides.is_empty() || !ours.has(one) {
        return Some("they do not belong to two of the compared definitions");
    }
    if ours.has(other) || sides.iter().any(|side| side.has(one)) {
        return Some("one of them belongs to both definitions");
    }
    for side in sides {
        let side = side.definition.path.as_str();
        if !(seen.insert((side, &one.path)) && seen.insert((side, &other.path))) {
            return Some("one of them is in another pair");
        }
    }
    None
}

/// Two records that are the same.
#[derive(Clone, Copy)]
pub(super) struct Match<'a> {
    pub(super) ours: &'a Record,
    pub(super) theirs: &'a Record,
    /// Whether a person said so.
    is_stated: bool,
}

/// What two definitions have in common, and what is left.
pub(super) struct Matches<'a> {
    pub(super) both: Vec<Match<'a>>,
    pub(super) ours: Vec<&'a Record>,
    pub(super) theirs: Vec<&'a Record>,
    pub(super) rest_differs: bool,
    /// The names of roles and systems that a person says are the same, two by two.
    aliases: Vec<[&'a str; 2]>,
}

/// The records of a definition that have no match yet.
fn rest<'a>(side: &Side<'a>, both: &[Match<'a>]) -> Vec<&'a Record> {
    let is_matched = |part: &Record| {
        let mut both = both.iter();
        both.any(|m| m.ours.path == part.path || m.theirs.path == part.path)
    };
    let parts = side.parts.iter().copied();
    parts.filter(|part| !is_matched(part)).collect()
}

/// The records by their type and name. A name that is there twice does not say which one is meant.
fn by_key<'a>(parts: &[&'a Record]) -> BTreeMap<(&'a str, String), &'a Record> {
    let mut found: BTreeMap<(&str, String), Vec<&Record>> = BTreeMap::new();
    for part in parts {
        let key = (part.kind(), plain(part.text("name")));
        found.entry(key).or_default().push(part);
    }
    let only = |(key, parts): ((&'a str, String), Vec<&'a Record>)| match parts.as_slice() {
        [one] if !key.1.is_empty() => Some((key, *one)),
        _ => None,
    };
    found.into_iter().filter_map(only).collect()
}

impl<'a> Matches<'a> {
    pub(super) fn new(ours: &Side<'a>, theirs: &Side<'a>, asked: &Comparing) -> Self {
        // A record that both have is the same, whatever its name
        let shared = ours.parts.iter().filter(|part| theirs.has(part));
        let shared = shared.map(|part| Match {
            ours: part,
            theirs: part,
            is_stated: false,
        });
        let mut both: Vec<Match<'a>> = shared.collect();
        for (one, other) in &asked.same {
            let of = |side: &Side<'a>| {
                let mut parts = side.parts.iter().copied();
                parts.find(|part| part.id() == one || part.id() == other)
            };
            if let (Some(ours), Some(theirs)) = (of(ours), of(theirs)) {
                both.push(Match {
                    ours,
                    theirs,
                    is_stated: true,
                });
            }
        }
        let named = by_key(&rest(theirs, &both));
        for (key, ours) in by_key(&rest(ours, &both)) {
            both.extend(named.get(&key).map(|theirs| Match {
                ours,
                theirs,
                is_stated: false,
            }));
        }
        both.sort_by_key(|m| m.ours.name());
        Self {
            ours: rest(ours, &both),
            theirs: rest(theirs, &both),
            both,
            rest_differs: asked.rest_differs,
            aliases: Vec::new(),
        }
    }

    /// Adds the roles and systems that a person says are the same.
    pub(super) fn with_aliases(mut self, records: &'a Records, pairs: &[(String, String)]) -> Self {
        let name = |id: &str| {
            let record = records.by_id(id)?;
            let is_one = PERFORMERS.contains(&record.kind());
            is_one.then(|| record.text("name"))
        };
        self.aliases = (pairs.iter())
            .filter_map(|(one, other)| Some([name(one)?, name(other)?]))
            .collect();
        self
    }

    /// The record of the other definition that is the same as one of the first.
    pub(super) fn of(&self, ours: &Record) -> Option<&'a Record> {
        let mut both = self.both.iter();
        both.find(|m| m.ours.path == ours.path).map(|m| m.theirs)
    }

    /// What a claim adds about the matches that a person stated.
    pub(super) fn stated(&self, theirs: &[&Record]) -> String {
        let is_in = |m: &&Match<'_>| m.is_stated && theirs.iter().any(|t| t.path == m.theirs.path);
        let stated: Vec<&Match<'_>> = self.both.iter().filter(is_in).collect();
        match (stated.as_slice(), theirs) {
            ([], _) => String::new(),
            ([one], [_]) => format!(" (a person matched it with {})", named(one.ours)),
            (all, _) => {
                let pair = |m: &&Match<'_>| format!("{} with {}", named(m.theirs), named(m.ours));
                let all: Vec<String> = all.iter().map(pair).collect();
                format!(" (a person matched {})", all.join("; "))
            },
        }
    }

    /// What a claim adds about the roles and systems with these names that a person called the same.
    pub(super) fn called_same(&self, names: &[String]) -> String {
        let names: BTreeSet<String> = names.iter().map(|name| self.canonical(name)).collect();
        let all = self.aliases.iter();
        let all = all.filter(|pair| {
            plain(pair[0]) != plain(pair[1]) && names.contains(&self.canonical(pair[0]))
        });
        let all: Vec<String> = all
            .map(|[one, other]| format!("{} and {}", quoted(one), quoted(other)))
            .collect();
        if all.is_empty() {
            return String::new();
        }
        format!(" (a person said that {} are the same)", all.join(", and "))
    }

    /// The name that stands for all that a person says are the same, one after the other.
    pub(super) fn canonical(&self, name: &str) -> String {
        let pairs: Vec<[String; 2]> = self.aliases.iter().map(|pair| pair.map(plain)).collect();
        let mut same = BTreeSet::from([plain(name)]);
        loop {
            let near = pairs
                .iter()
                .filter(|pair| pair.iter().any(|one| same.contains(one)));
            let more: BTreeSet<String> = near.flatten().cloned().collect();
            let before = same.len();
            same.extend(more);
            if same.len() == before {
                return same.pop_first().unwrap_or_default();
            }
        }
    }

    /// Whether two names stand for one role or system.
    fn is_same(&self, one: &str, other: &str) -> bool {
        self.canonical(one) == self.canonical(other)
    }

    /// Whether two sides name other people or systems, and whether that is sure. `None` if they do not
    /// differ, or if one of them names nobody.
    pub(super) fn differ(
        &self,
        [ours, theirs]: [&[&Record]; 2],
        sides: [&Side<'_>; 2],
    ) -> Option<bool> {
        let names = |of: &[&Record]| -> Vec<String> {
            of.iter().map(|one| plain(one.text("name"))).collect()
        };
        let (one, other) = (names(ours), names(theirs));
        let is_open = |names: &[String]| {
            let is_open = |name: &String| name.is_empty() || name == NOT_STATED;
            names.is_empty() || names.iter().any(is_open)
        };
        let has_all = |these: &[String], those: &[String]| {
            let has = |name: &String| these.iter().any(|one| self.is_same(one, name));
            those.iter().all(has)
        };
        let are_same = has_all(&one, &other) && has_all(&other, &one);
        if are_same || is_open(&one) || is_open(&other) {
            return None;
        }
        let is_system = |one: &Record| matches!(one.kind(), "component" | "technology");
        let are_all = |of: &[&Record]| of.iter().all(|one| is_system(one));
        let is_none = |of: &[&Record]| !of.iter().any(|one| is_system(one));
        let are_unlike = (are_all(ours) && is_none(theirs)) || (is_none(ours) && are_all(theirs));
        let knows_all = |side: &Side<'_>| {
            let mut all = one.iter().chain(&other);
            all.all(|name| side.known.iter().any(|known| self.is_same(known, name)))
        };
        Some(are_unlike || sides.into_iter().any(knows_all))
    }
}

/// The passages that support a record, by the source that they come from.
fn passages<'a>(records: &'a Records, of: &Record) -> Vec<Vec<&'a Record>> {
    let behind = records.targets(of, "evidenced-by").into_iter();
    let mut found: Vec<Vec<&Record>> = Vec::new();
    for one in by_name(behind.filter(|one| one.kind() == "evidence-item")) {
        let same = found.iter_mut().find(|all| {
            let mut all = all.iter();
            all.any(|other| source(other) == source(one))
        });
        match same {
            Some(all) => all.push(one),
            None => found.push(vec![one]),
        }
    }
    found
}

/// What two pieces of evidence have in common if they come from one source.
pub(super) fn source(evidence: &Record) -> String {
    let named = without_blanks(evidence.text("source_ref"));
    if evidence.kind() == "evidence-item" && !named.is_empty() {
        named.to_owned()
    } else {
        evidence.address()
    }
}

/// A statement about a record that a source has: once for each source, with its words.
pub(super) fn with_quotes<'a>(
    records: &'a Records,
    of: &Record,
    text: &str,
    more: &str,
) -> Said<'a> {
    let all = passages(records, of);
    let claim = |of_source: &Vec<&'a Record>| {
        let evidence = *of_source.first()?;
        let quote = without_blanks(evidence.text("exact_quote"));
        let quote = (!quote.is_empty()).then(|| format!(": \"{quote}\""));
        Some(Claim {
            text: format!("{text}{}{more}", quote.unwrap_or_default()),
            evidence,
        })
    };
    Said {
        claims: all.iter().filter_map(claim).collect(),
        evidence: all.concat(),
    }
}

/// A statement that no single passage says. The first one stands for all behind these records.
pub(super) fn without_quotes<'a>(records: &'a Records, of: &[&Record], text: &str) -> Said<'a> {
    let all = of.iter().flat_map(|one| passages(records, one));
    let evidence = all.collect::<Vec<_>>().concat();
    let claim = |evidence: &&'a Record| Claim {
        text: text.to_owned(),
        evidence,
    };
    Said {
        claims: evidence.first().map(claim).into_iter().collect(),
        evidence,
    }
}
