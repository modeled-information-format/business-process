//! Reads a desktop sample, strictly: whatever is not expected makes the whole file unusable.

use jiff::civil::Date;
use jiff::fmt::temporal::Pieces;
use jiff::{SignedDuration, Timestamp};
use roxmltree::{Document, Node};

use super::DesktopError;

/// The longest time from the start mark to the end mark. A proposal: no source gives a number.
const MINUTES: i64 = 30;
const START: &str = "Recording started";
const END: &str = "Recording ended";

/// What an event may hold: the attribute, and the kind of its value.
const NAME: (&str, &str) = ("concept:name", "string");
const TIME: (&str, &str) = ("time:timestamp", "date");
const APPLICATION: (&str, &str) = ("application", "string");

const EXTENSIONS: [[&str; 3]; 2] = [
    [
        "Concept",
        "concept",
        "http://www.xes-standard.org/concept.xesext",
    ],
    ["Time", "time", "http://www.xes-standard.org/time.xesext"],
];

const XES: &str = "http://www.xes-standard.org/";
/// The versions of XES, with the two ways to write those of IEEE 1849.
const VERSIONS: [&str; 6] = [
    "1.0",
    "2.0",
    "1849-2016",
    "1849.2016",
    "1849-2023",
    "1849.2023",
];

/// Attributes of XES that a message may name. Any other key can be content itself.
const USUAL: [&str; 8] = [
    "concept:instance",
    "identity:id",
    "lifecycle:model",
    "lifecycle:state",
    "lifecycle:transition",
    "org:group",
    "org:resource",
    "org:role",
];

/// One step between the marks.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Step {
    /// The number of the event in its recording. The start mark is event 1.
    pub(super) event: usize,
    pub(super) name: String,
    pub(super) application: Option<String>,
}

/// One recording, from mark to mark.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Recording {
    /// The day on which it started, as its time gives it: where the worker was, or in UTC.
    pub(super) day: Date,
    pub(super) start: Timestamp,
    pub(super) end: Timestamp,
    /// The number of its events, with the marks.
    pub(super) events: usize,
    pub(super) steps: Vec<Step>,
}

struct Event {
    name: String,
    moment: Timestamp,
    day: Date,
    application: Option<String>,
}

pub(super) fn read(text: &str) -> Result<Vec<Recording>, DesktopError> {
    let document = Document::parse(text).map_err(|error| match error {
        roxmltree::Error::DtdDetected => DesktopError::DocumentType,
        // Its own message can hold a part of the content
        error => {
            let place = error.pos();
            // The reader gives the start of the file where it has no place
            let place = if (place.row, place.col) == (1, 1) {
                "from its start on, or it ends too early".to_owned()
            } else {
                format!("at line {}, column {}", place.row, place.col)
            };
            DesktopError::Xml { place }
        },
    })?;
    let log = document.root_element();
    if log.tag_name().name() != "log" {
        return Err(DesktopError::NoSample {
            reason: "is not a XES log",
        });
    }
    let beside = || more("the file", "holds something beside its recordings");
    // A prefix or an address of a namespace can hold anything
    let declares_more = |node: Node<'_, '_>| {
        (node.namespaces()).any(|one| {
            one.uri() != roxmltree::NS_XML_URI && (one.name().is_some() || one.uri() != XES)
        })
    };
    if document.descendants().any(declares_more) {
        return Err(more(
            "the file",
            "declares an XML namespace other than that of XES",
        ));
    }
    let is_expected = log.attributes().all(|one| match one.name() {
        _ if one.namespace().is_some() => false,
        "xes.version" => true,
        "xes.features" => matches!(one.value(), "" | "nested-attributes"),
        _ => false,
    });
    if !is_expected || parts(document.root()).any(|node| node != log) {
        return Err(beside());
    }
    let version = log.attribute("xes.version");
    if version.is_some_and(|version| !VERSIONS.contains(&version)) {
        return Err(DesktopError::Version);
    }
    let mut traces = Vec::new();
    for node in parts(log) {
        match node.tag_name().name() {
            "trace" => traces.push(node),
            "extension" => extension(node)?,
            _ => return Err(beside()),
        }
    }
    if traces.is_empty() {
        return Err(DesktopError::NoSample {
            reason: "holds no recording",
        });
    }
    // Every event is read before any mark is looked at, so that a file that holds too much is
    // always refused for that
    let mut read = Vec::new();
    for (number, trace) in (1..).zip(traces) {
        let place = format!("recording {number}");
        read.push((events(trace, &place)?, place));
    }
    let mut recordings: Vec<Recording> = Vec::new();
    for (events, place) in read {
        let one = recording(events, &place)?;
        if recordings.contains(&one) {
            return Err(DesktopError::Again { place });
        }
        recordings.push(one);
    }
    Ok(recordings)
}

fn more(place: &str, what: &str) -> DesktopError {
    DesktopError::More {
        place: place.to_owned(),
        what: what.to_owned(),
    }
}

/// What a node holds, but for blank text. Comments and other text count.
fn parts<'a, 'i>(node: Node<'a, 'i>) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children()
        .filter(|child| !(child.is_text() && child.text().unwrap_or_default().trim().is_empty()))
}

/// Whether a node has no other XML attributes than these.
fn has_only(node: Node<'_, '_>, names: &[&str]) -> bool {
    node.attributes()
        .all(|one| one.namespace().is_none() && names.contains(&one.name()))
}

fn extension(node: Node<'_, '_>) -> Result<(), DesktopError> {
    let names = ["name", "prefix", "uri"];
    let given = names.map(|name| node.attribute(name).unwrap_or_default());
    if EXTENSIONS.contains(&given) && has_only(node, &names) && parts(node).next().is_none() {
        return Ok(());
    }
    Err(more(
        "the file",
        "declares an extension other than Concept and Time",
    ))
}

fn events(trace: Node<'_, '_>, place: &str) -> Result<Vec<Event>, DesktopError> {
    let is_event = |node: Node<'_, '_>| node.tag_name().name() == "event";
    if !has_only(trace, &[]) || !parts(trace).all(is_event) {
        return Err(more(place, "holds something beside its events"));
    }
    (1..)
        .zip(parts(trace))
        .map(|(number, node)| event(node, &format!("{place}, event {number}")))
        .collect()
}

fn event(node: Node<'_, '_>, place: &str) -> Result<Event, DesktopError> {
    let mut found = [None; 3];
    if !has_only(node, &[]) {
        return Err(foreign(place));
    }
    for part in parts(node) {
        let key = part.attribute("key").ok_or_else(|| foreign(place))?;
        if !has_only(part, &["key", "value"]) {
            return Err(foreign(place));
        }
        let expected = [NAME, TIME, APPLICATION].into_iter().zip(&mut found);
        let Some(((_, kind), slot)) = expected.into_iter().find(|((name, _), _)| *name == key)
        else {
            return Err(unexpected(place, part, key));
        };
        if part.tag_name().name() != kind {
            let what = format!("holds the attribute '{key}' as another kind of value");
            return Err(more(place, &what));
        }
        if parts(part).next().is_some() {
            return Err(more(place, "holds an attribute with content of its own"));
        }
        if slot.is_some() {
            let what = format!("holds the attribute '{key}' twice");
            return Err(more(place, &what));
        }
        *slot = Some(part.attribute("value").unwrap_or_default());
    }
    let [name, time, application] = found.map(|value| value.filter(|v| !v.trim().is_empty()));
    let without = |part| DesktopError::Incomplete {
        place: place.to_owned(),
        part,
    };
    let name = name.ok_or_else(|| without("step name"))?;
    // Without a zone nobody can tell which event was first
    let moment = time.and_then(|time| Some((time.parse().ok()?, Pieces::parse(time).ok()?.date())));
    let (moment, day) = moment.ok_or_else(|| without("time that can be read, with its zone"))?;
    Ok(Event {
        name: name.to_owned(),
        moment,
        day,
        application: application.map(str::to_owned),
    })
}

fn foreign(place: &str) -> DesktopError {
    more(place, "holds something that is no attribute of XES")
}

/// Names the attribute if it is one of XES, and otherwise its line.
fn unexpected(place: &str, part: Node<'_, '_>, key: &str) -> DesktopError {
    if USUAL.contains(&key) {
        return more(place, &format!("holds the attribute '{key}'"));
    }
    let line = part.document().text_pos_at(part.range().start).row;
    let what = format!("holds an attribute that is not allowed, at line {line}");
    more(place, &what)
}

/// The steps of a recording that starts and ends with its marks.
fn recording(events: Vec<Event>, place: &str) -> Result<Recording, DesktopError> {
    let marks = |place: String, what| Err(DesktopError::Marks { place, what });
    let at = |index: usize| format!("{place}, event {}", index + 1);
    let find = |mark: &str| {
        let places = events.iter().enumerate();
        let mut places = places.filter(|(_, event)| event.name == mark);
        (places.next(), places.next().map(|(index, _)| index))
    };
    let (Some((from, start)), start_again) = find(START) else {
        return marks(place.to_owned(), "has no start mark");
    };
    let (Some((to, end)), end_again) = find(END) else {
        return marks(place.to_owned(), "has no end mark");
    };
    if let Some(index) = start_again {
        return marks(at(index), "is a second start mark");
    }
    if let Some(index) = end_again {
        return marks(at(index), "is a second end mark");
    }
    if from > 0 {
        return marks(at(0), "is before the start mark");
    }
    if to + 1 < events.len() {
        return marks(at(to + 1), "is after the end mark");
    }
    let mut pairs = events.windows(2).enumerate();
    let is_turned = |pair: &[Event]| matches!(pair, [one, next] if next.moment < one.moment);
    if let Some((index, _)) = pairs.find(|(_, pair)| is_turned(pair)) {
        return Err(DesktopError::Order {
            place: at(index + 1),
        });
    }
    if end.moment.duration_since(start.moment) > SignedDuration::from_mins(MINUTES) {
        return Err(DesktopError::TooLong {
            place: place.to_owned(),
            minutes: MINUTES,
        });
    }
    if to < 2 {
        return Err(DesktopError::NoStep {
            place: place.to_owned(),
        });
    }
    let (day, number) = (start.day, events.len());
    let (start, end) = (start.moment, end.moment);
    let between = (1..).zip(events).skip(1).take(to - 1);
    let step = |(event, one): (usize, Event)| Step {
        event,
        name: one.name,
        application: one.application,
    };
    Ok(Recording {
        day,
        start,
        end,
        events: number,
        steps: between.map(step).collect(),
    })
}
