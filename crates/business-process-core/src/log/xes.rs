//! XES, the IEEE 1849 format.

use std::collections::BTreeSet;

use roxmltree::{Document, Node};

use super::{Event, EventLog, LogError, count, time};

pub(super) fn read(
    text: &str,
    case_type: Option<&str>,
    digest: String,
) -> Result<EventLog, LogError> {
    let document = Document::parse(text).map_err(|source| match source {
        roxmltree::Error::DtdDetected => LogError::DocumentType,
        source => LogError::Xml { source },
    })?;
    let log = document.root_element();
    if children(log, "object-types").next().is_some() || children(log, "objects").next().is_some() {
        return Err(LogError::Unsupported {
            format: "OCEL 2.0 as XML",
        });
    }
    if log.tag_name().name() != "log" {
        return Err(LogError::NotALog {
            reason: "the root element is not 'log'",
        });
    }
    if case_type.is_some() {
        return Err(LogError::NoCaseType);
    }
    let mut found = Found::default();
    for event in children(log, "event") {
        found.add(event, None);
    }
    let given: BTreeSet<String> = (children(log, "trace"))
        .filter_map(|trace| attribute(trace, "concept:name"))
        .collect();
    let mut names = BTreeSet::new();
    let (mut unnamed, mut again, mut empty) = (0, 0, 0);
    for (place, trace) in children(log, "trace").enumerate() {
        let name = attribute(trace, "concept:name");
        let has_name = name.is_some();
        let case = name.unwrap_or_else(|| {
            let mut name = format!("trace number {}", place + 1);
            while given.contains(&name) {
                name.push_str(" (no name)");
            }
            name
        });
        let before = found.events.len();
        for event in children(trace, "event") {
            found.add(event, Some(&case));
        }
        if found.events.len() == before {
            empty += 1;
        } else if !has_name {
            unnamed += 1;
        } else if !names.insert(case) {
            again += 1;
        }
    }
    let notes = [
        (found.unnamed, "event", "without an activity name, left out"),
        (unnamed, "trace", "without a name, each counted as a case"),
        (
            again,
            "trace",
            "with the name of an earlier one, counted as the same case",
        ),
        (empty, "trace", "without an event that has a name"),
    ];
    Ok(EventLog {
        format: "xes",
        digest,
        case_is: "one trace".to_owned(),
        events: found.events,
        notes: (notes.into_iter())
            .filter(|(number, _, _)| *number > 0)
            .map(|(number, what, how)| format!("{} {how}", count(number, what)))
            .collect(),
    })
}

#[derive(Default)]
struct Found {
    events: Vec<Event>,
    unnamed: usize,
}

impl Found {
    fn add(&mut self, event: Node<'_, '_>, case: Option<&str>) {
        let Some(activity) = attribute(event, "concept:name") else {
            self.unnamed += 1;
            return;
        };
        let transition = attribute(event, "lifecycle:transition");
        self.events.push(Event {
            activity,
            time: attribute(event, "time:timestamp").as_deref().and_then(time),
            attributes: attributes(event).collect(),
            cases: case.map(str::to_owned).into_iter().collect(),
            complete: transition.is_none_or(|t| t.trim().eq_ignore_ascii_case("complete")),
        });
    }
}

/// The parts of `node` with this name. The namespace does not count, because many logs leave it out.
fn children<'a, 'i>(node: Node<'a, 'i>, name: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children()
        .filter(move |child| child.tag_name().name() == name)
}

fn attributes(node: Node<'_, '_>) -> impl Iterator<Item = (String, String)> {
    let pair = |child: Node<'_, '_>| {
        let (key, value) = (child.attribute("key")?, child.attribute("value")?);
        // XML writes true and false as 1 and 0 too
        let value = match (child.tag_name().name(), value.trim()) {
            ("boolean", "1") => "true",
            ("boolean", "0") => "false",
            _ => value,
        };
        Some((key.to_owned(), value.to_owned()))
    };
    node.children().filter_map(pair)
}

fn attribute(node: Node<'_, '_>, key: &str) -> Option<String> {
    let mut all = attributes(node);
    let found = all.find(|(name, _)| name == key).map(|(_, value)| value);
    found.filter(|value| !value.trim().is_empty())
}
