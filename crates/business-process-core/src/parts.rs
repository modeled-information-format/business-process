//! What belongs to a process. Every command that needs the exceptions or the rules of a process takes
//! them from here, so that none leaves out what another one tells.

use std::collections::BTreeSet;

use crate::Records;
use crate::log::flow::is_step;
use crate::records::Record;

/// The records of one process, beside its definition.
pub(crate) struct Parts<'a> {
    /// What the definition names with `has-element`, whether or not it still holds.
    pub(crate) named: Vec<&'a Record>,
    /// The exceptions that still hold, each with the files of what it is an exception of.
    pub(crate) exceptions: Vec<(&'a Record, Vec<&'a str>)>,
    /// The rules that still hold.
    pub(crate) rules: Vec<&'a Record>,
    /// The exceptions and rules that no longer hold, and the rules that are only about these.
    pub(crate) past: Vec<&'a Record>,
}

/// What a rule is about: by a link, or by an `entity_id` in its list.
pub(crate) fn governed<'a>(records: &'a Records, rule: &Record) -> Vec<&'a Record> {
    let ids = rule.list("applies_to_ids").iter();
    let ids = ids.filter_map(|id| records.by_id(id.as_str()?));
    let mut all = records.targets(rule, "governs-work");
    all.extend(ids);
    let mut seen = BTreeSet::new();
    all.retain(|one| seen.insert(one.path.as_str()));
    all
}

impl<'a> Parts<'a> {
    pub(crate) fn new(records: &'a Records, definition: &Record) -> Self {
        let mut seen = BTreeSet::new();
        let mut named = records.targets(definition, "has-element");
        named.retain(|one| seen.insert(one.path.as_str()));
        let mut own: BTreeSet<&str> = named.iter().map(|one| one.path.as_str()).collect();
        let steps = named.iter().filter(|one| is_step(one));
        let mut steps: BTreeSet<&str> = steps.map(|one| one.path.as_str()).collect();
        steps.insert(definition.path.as_str());

        let of_kind = |kind| {
            let mut all: Vec<&Record> = records.iter().filter(|one| one.kind() == kind).collect();
            all.sort_by_key(|one| one.name());
            all
        };
        let exceptions = of_kind("process-exception").into_iter().map(|one| {
            let of = records.targets(one, "exception-of").into_iter();
            let of = of.map(|of| of.path.as_str());
            (one, of.filter(|of| steps.contains(of)).collect())
        });
        let exceptions = exceptions.filter(|(one, of): &(&Record, Vec<&str>)| {
            !of.is_empty() || own.contains(one.path.as_str())
        });
        let (exceptions, past): (Vec<_>, Vec<_>) =
            exceptions.partition(|(one, _)| one.is_current());

        own.insert(definition.path.as_str());
        own.extend(
            exceptions
                .iter()
                .chain(&past)
                .map(|(one, _)| one.path.as_str()),
        );
        let rules = of_kind("process-rule").into_iter().filter(|rule| {
            let mut about = governed(records, rule).into_iter();
            own.contains(rule.path.as_str()) || about.any(|one| own.contains(one.path.as_str()))
        });
        let past = past.into_iter().map(|(one, _)| one);
        let past: Vec<&Record> = past.collect();
        let is_past = |one: &Record| past.iter().any(|past| past.path == one.path);
        let (rules, past_rules): (Vec<_>, Vec<_>) = rules.partition(|rule| {
            let mut about = governed(records, rule).into_iter();
            let mut holds = about.any(|one| own.contains(one.path.as_str()) && !is_past(one));
            holds |= named.iter().any(|one| one.path == rule.path);
            rule.is_current() && holds
        });
        Self {
            named,
            exceptions,
            rules,
            past: past.into_iter().chain(past_rules).collect(),
        }
    }
}
