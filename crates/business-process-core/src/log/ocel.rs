//! OCEL 2.0 in its JSON form.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Event, EventLog, LogError, count, time};

pub(super) fn read(
    text: &str,
    case_type: Option<&str>,
    digest: String,
) -> Result<EventLog, LogError> {
    let log: Value = serde_json::from_str(text).map_err(|source| LogError::Json { source })?;
    if log.get("ocel:events").is_some() {
        return Err(LogError::Unsupported { format: "OCEL 1.0" });
    }
    let part = |name| log[name].as_array();
    let (Some(events), Some(objects)) = (part("events"), part("objects")) else {
        return Err(LogError::NotALog {
            reason: "it has no list of events and list of objects",
        });
    };
    let types = types(objects)?;
    let mut linked = Vec::new();
    let mut unknown = 0;
    let mut ids = BTreeSet::new();
    for (place, event) in events.iter().enumerate() {
        let (id, activity) = id_and_type(event, "event", place)?;
        if !ids.insert(id) {
            return Err(repeated("events", id));
        }
        let mut found = BTreeSet::new();
        for link in event["relationships"].as_array().into_iter().flatten() {
            let object = link["objectId"].as_str().unwrap_or_default();
            if let Some(kind) = types.get(object) {
                found.insert((*kind, object));
            } else {
                unknown += 1;
            }
        }
        linked.push((event, activity, found));
    }
    let used: BTreeSet<&str> = (linked.iter())
        .flat_map(|(_, _, found)| found.iter().map(|(kind, _)| *kind))
        .collect();
    let case_type = case_type.map_or_else(|| only(&used), |name| used.get(name).copied());
    let Some(case_type) = case_type else {
        return Err(if used.is_empty() {
            LogError::NoCases
        } else {
            let known: Vec<&str> = used.into_iter().collect();
            LogError::CaseType {
                known: known.join(", "),
            }
        });
    };
    let events: Vec<Event> = (linked.into_iter())
        .map(|(event, activity, found)| Event {
            activity: activity.to_owned(),
            time: event["time"].as_str().and_then(time),
            attributes: attributes(event),
            cases: (found.into_iter().filter(|(kind, _)| *kind == case_type))
                .map(|(_, object)| object.to_owned())
                .collect(),
            complete: true,
        })
        .collect();
    let seen: BTreeSet<&String> = events.iter().flat_map(|e| &e.cases).collect();
    let all = types.values().filter(|kind| **kind == case_type).count();
    let mut notes = Vec::new();
    if unknown > 0 {
        notes.push(format!(
            "{} from an event to an object that the log does not hold",
            count(unknown, "link")
        ));
    }
    if all > seen.len() {
        let idle = count(all - seen.len(), "object");
        notes.push(format!("{idle} of type {case_type} without an event"));
    }
    Ok(EventLog {
        format: "ocel-2.0",
        digest,
        case_is: format!("one object of type {case_type}"),
        events,
        notes,
    })
}

/// The type of each object by its id.
fn types(objects: &[Value]) -> Result<BTreeMap<&str, &str>, LogError> {
    let mut types = BTreeMap::new();
    for (place, object) in objects.iter().enumerate() {
        let (id, kind) = id_and_type(object, "object", place)?;
        if types.insert(id, kind).is_some() {
            return Err(repeated("objects", id));
        }
    }
    Ok(types)
}

fn repeated(items: &'static str, id: &str) -> LogError {
    LogError::Repeated {
        items,
        id: id.to_owned(),
    }
}

fn id_and_type<'a>(
    item: &'a Value,
    name: &str,
    place: usize,
) -> Result<(&'a str, &'a str), LogError> {
    let part = |part| {
        let text = item[part].as_str().filter(|text| !text.trim().is_empty());
        text.ok_or_else(|| LogError::Incomplete {
            item: format!("{name} number {}", place + 1),
            part,
        })
    };
    Ok((part("id")?, part("type")?))
}

/// The one item of a set, if there is only one.
fn only<'a>(items: &BTreeSet<&'a str>) -> Option<&'a str> {
    items.first().copied().filter(|_| items.len() == 1)
}

fn attributes(event: &Value) -> Vec<(String, String)> {
    let one = |attribute: &Value| {
        let value = match &attribute["value"] {
            Value::Null => return None,
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        Some((attribute["name"].as_str()?.to_owned(), value))
    };
    let all = event["attributes"].as_array().into_iter().flatten();
    all.filter_map(one).collect()
}
