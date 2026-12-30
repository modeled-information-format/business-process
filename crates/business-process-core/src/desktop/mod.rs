//! Short recordings of work on a desktop, whose start and end the worker marks, turned into evidence.
//!
//! Nothing here records. What a recording holds beyond the known activities and applications of the
//! process never reaches a record, a message or the output.

mod error;
mod read;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub use error::DesktopError;
use read::{Recording, Step};

use crate::Records;
use crate::log::record::{plain, uuid, yaml};
use crate::log::summary::process;
use crate::log::{count, hex};
use crate::records::Record;

const AGENT: &str = concat!("business-process ", env!("CARGO_PKG_VERSION"));

/// What only a person can say about a recording. All of it goes into the record.
#[derive(Debug)]
pub struct Statement {
    /// The `entity_id` of the new record. If the file holds several recordings, a number follows it.
    pub entity_id: String,
    /// The address of the recording, which stays where it is. A path can hold the name of a user.
    pub source_ref: String,
    /// The role of the worker, never a name.
    pub informant_role: String,
    /// The legal basis for handling the recording.
    pub legal_basis: String,
    /// `yes` or `not-applicable`. With any other value the recording is not used.
    pub participation_agreed: String,
    /// The classification of the recording.
    pub sensitivity: String,
    /// The day after which the recording has to be deleted.
    pub delete_after: Date,
}

impl Statement {
    /// Whether everything is stated, the worker agreed, and the recording may still be there. Ask this before you open the recording.
    ///
    /// # Errors
    ///
    /// Fails if the worker did not agree, if the recording should be gone by `now`, or if a statement
    /// is empty or cannot be used.
    pub fn check(&self, now: Timestamp) -> Result<(), DesktopError> {
        if !matches!(self.participation_agreed.as_str(), "yes" | "not-applicable") {
            return Err(DesktopError::NotAgreed);
        }
        if self.delete_after < TimeZone::UTC.to_datetime(now).date() {
            return Err(DesktopError::Kept);
        }
        let stated = [
            ("--id", &self.entity_id),
            ("--source-ref", &self.source_ref),
            ("--informant-role", &self.informant_role),
            ("--legal-basis", &self.legal_basis),
            ("--sensitivity", &self.sensitivity),
        ];
        if let Some((option, _)) = stated.iter().find(|(_, value)| value.trim().is_empty()) {
            return Err(DesktopError::Empty { option });
        }
        let id = &self.entity_id;
        if id.trim() != id {
            return Err(DesktopError::BlankId { id: id.clone() });
        }
        let is_taken = matches!(id.to_lowercase().as_str(), "index" | "log");
        if is_taken || id.contains(|sign: char| matches!(sign, '/' | '\\') || sign.is_control()) {
            return Err(DesktopError::FileName { id: id.clone() });
        }
        Ok(())
    }
}

/// The recordings of one file.
#[derive(Debug)]
pub struct DesktopSample {
    digest: String,
    recordings: Vec<Recording>,
}

impl DesktopSample {
    /// Reads a XES file in which each trace is one recording. An event may hold a step name, a time
    /// with its zone, and an application. The first is `Recording started`, the last `Recording ended`.
    ///
    /// # Errors
    ///
    /// Fails if the file holds anything else, or if a recording is not whole, in order and short.
    pub fn parse(content: &[u8]) -> Result<Self, DesktopError> {
        let text = std::str::from_utf8(content).map_err(|_| DesktopError::NotText)?;
        Ok(Self {
            digest: hex(&Sha256::digest(content)),
            recordings: read::read(text.trim_start_matches('\u{feff}'))?,
        })
    }
}

/// A step that the process has.
#[derive(Debug)]
struct Seen<'a> {
    event: usize,
    /// The activities that have the name of the step. More than one if they share it.
    activities: Vec<&'a Record>,
    /// The application, if the records name it.
    application: Option<&'a str>,
}

/// One recording, held against the process.
#[derive(Debug)]
struct Item<'a> {
    entity_id: String,
    urn: String,
    number: usize,
    recording: &'a Recording,
    seen: Vec<Seen<'a>>,
    /// The events whose name no activity has.
    unknown_steps: Vec<usize>,
    /// The events of known activities in an application that the records do not name.
    unknown_applications: Vec<usize>,
}

/// Desktop samples as evidence for a process.
#[derive(Debug)]
pub struct DesktopImport<'a> {
    process: &'a Record,
    digest: &'a str,
    stated: &'a Statement,
    items: Vec<Item<'a>>,
}

impl<'a> DesktopImport<'a> {
    /// Holds the recordings against a process. Its `entity_id` can be left out where the records
    /// hold one process.
    ///
    /// # Errors
    ///
    /// Fails if [`Statement::check`] does, if the process is not clear, if a record has the
    /// `entity_id` already, if a recording ends after `now` or should be gone by then, or if it shows
    /// no known activity.
    pub fn new(
        sample: &'a DesktopSample,
        records: &'a Records,
        process_id: Option<&str>,
        stated: &'a Statement,
        now: Timestamp,
    ) -> Result<Self, DesktopError> {
        stated.check(now)?;
        let process = process(records, process_id).map_err(DesktopError::Process)?;
        let known = Known::of(records, process);
        let is_single = sample.recordings.len() == 1;
        let mut items = Vec::new();
        for (number, recording) in (1..).zip(&sample.recordings) {
            let entity_id = if is_single {
                stated.entity_id.clone()
            } else {
                format!("{}-{number}", stated.entity_id)
            };
            // The file is named after it, and some systems see no difference in capitals
            let mut others = records.iter().map(Record::id);
            if let Some(id) = others.find(|id| id.to_lowercase() == entity_id.to_lowercase()) {
                return Err(DesktopError::UsedId { id: id.to_owned() });
            }
            if recording.end > now {
                return Err(DesktopError::Future {
                    place: format!("recording {number}"),
                });
            }
            let id = uuid(&json!([sample.digest, process.urn, entity_id]));
            let mut item = Item {
                urn: format!("urn:mif:{id}"),
                entity_id,
                number,
                recording,
                seen: Vec::new(),
                unknown_steps: Vec::new(),
                unknown_applications: Vec::new(),
            };
            for step in &recording.steps {
                item.add(step, &known);
            }
            if item.seen.is_empty() {
                let events = item.unknown_steps.iter().map(usize::to_string);
                return Err(DesktopError::NothingKnown {
                    place: format!("recording {number}"),
                    events: events.collect::<Vec<_>>().join(", "),
                });
            }
            items.push(item);
        }
        Ok(Self {
            process,
            digest: &sample.digest,
            stated,
            items,
        })
    }

    /// Whether every step and application is known, and belongs to one activity.
    pub fn is_clear(&self) -> bool {
        self.items.iter().all(|item| {
            item.unknown_steps.is_empty()
                && item.unknown_applications.is_empty()
                && item.shared().is_empty()
        })
    }

    /// What was seen, by the number of the event, and the links that a person has to add.
    pub fn to_json(&self) -> Value {
        let recordings = self.items.iter().map(|item| {
            let seen = item.seen.iter().filter_map(|seen| {
                let activity = seen.only()?;
                Some(json!({"event": seen.event, "activity": activity.name()}))
            });
            json!({
                "id": item.entity_id,
                "captured_on": item.recording.day.to_string(),
                "activities": seen.collect::<Value>(),
                "unknown_steps": item.unknown_steps,
                "unknown_applications": item.unknown_applications,
                "shared_names": item.shared(),
            })
        });
        let links = self.items.iter().flat_map(|item| {
            let mut done = BTreeSet::new();
            let activities = item.seen.iter().filter_map(Seen::only);
            let activities = activities.filter(move |one| done.insert(one.path.as_str()));
            activities
                .map(|one| json!({"record": one.path, "type": "evidenced-by", "target": item.urn}))
        });
        json!({
            "source_digest": format!("sha256:{}", self.digest),
            "recordings": recordings.collect::<Value>(),
            "links": links.collect::<Value>(),
        })
    }

    /// Each recording as an `evidence-item` record, with its `entity_id`. They hold no time but the
    /// day, and no name that the records of the process do not have.
    pub fn to_records(&self, created: Timestamp) -> Vec<(String, String)> {
        let items = self.items.iter();
        items
            .map(|item| (item.entity_id.clone(), self.record(item, created)))
            .collect()
    }

    fn record(&self, item: &Item<'_>, created: Timestamp) -> String {
        let (stated, day) = (self.stated, item.recording.day);
        let title = format!("Desktop sample of {}, {day}", self.process.text("name"));
        let about = format!(
            "A worker recorded a part of this process on the desktop and marked its start and end. The recording shows {} of known activities.",
            count(item.seen.len(), "step")
        );
        let created = created.to_string();
        let mut front = json!({
            "id": item.urn.trim_start_matches("urn:mif:"),
            "type": "episodic",
            "created": created,
            "modified": created,
            "title": title,
            "summary": about,
            "namespace": "_episodic/evidence",
            "ontology": self.process.ontology(),
            "entity": {
                "name": title,
                "entity_type": "evidence-item",
                "entity_id": item.entity_id,
                "source_kind": "desktop-observation",
                "source_ref": stated.source_ref,
                "source_digest": format!("sha256:{}", self.digest),
                "locator": format!("Recording {}, events 1 to {}", item.number, item.recording.events),
                "informant_role": stated.informant_role,
                "captured_on": day.to_string(),
                "extraction_method": "tool",
                "extractor_version": AGENT,
                "legal_basis": stated.legal_basis,
                "participation_agreed": stated.participation_agreed,
                "sensitivity": stated.sensitivity,
                "delete_after": stated.delete_after.to_string(),
            },
            "temporal": {"validFrom": created, "recordedAt": created},
            "provenance": {
                "sourceType": "system_generated",
                "sourceRef": stated.source_ref,
                "agent": AGENT,
            },
        });
        if let Some(parts) = front.as_object_mut() {
            parts.retain(|_, value| !value.is_null());
        }
        let mut text = "---".to_owned();
        yaml(&front, "\n", &mut text);
        text.extend(["\n---\n\n# ", &plain(&title), "\n\n", &about, "\n\n"]);
        text.push_str("## Activities in the order seen\n\n");
        for (place, seen) in (1..).zip(&item.seen) {
            // Writing to a text cannot fail
            let _ = writeln!(text, "{place}. {}", seen.told());
        }
        text.push_str(&item.left_out());
        text
    }
}

impl<'a> Item<'a> {
    fn add(&mut self, step: &Step, known: &Known<'a>) {
        let Some(activities) = known.activities.get(step.name.as_str()) else {
            self.unknown_steps.push(step.event);
            return;
        };
        let given = step.application.as_deref();
        let application = given.and_then(|name| known.applications.get(name).copied());
        if given.is_some() && application.is_none() {
            self.unknown_applications.push(step.event);
        }
        self.seen.push(Seen {
            event: step.event,
            activities: activities.clone(),
            application,
        });
    }

    /// The events whose name belongs to several activities.
    fn shared(&self) -> Vec<usize> {
        let shared = self.seen.iter().filter(|seen| seen.only().is_none());
        shared.map(|seen| seen.event).collect()
    }

    /// The part of the record that says what is not in it, by number only.
    fn left_out(&self) -> String {
        let (steps, applications) = (self.unknown_steps.len(), self.unknown_applications.len());
        let mut lines = Vec::new();
        if steps > 0 {
            let (whose, they) = if steps == 1 {
                ("whose name belongs", "It")
            } else {
                ("whose names belong", "They")
            };
            let steps = count(steps, "step");
            lines.push(format!(
                "- {steps} {whose} to no activity of the process. {they} may lie between those above\n"
            ));
        }
        if applications > 0 {
            let steps = count(applications, "step");
            lines.push(format!(
                "- {steps} in an application that the records of the process do not name\n"
            ));
        }
        if lines.is_empty() {
            return String::new();
        }
        format!("\n## What was left out\n\n{}", lines.concat())
    }
}

impl<'a> Seen<'a> {
    /// The activity, if only one has the name.
    const fn only(&self) -> Option<&'a Record> {
        match self.activities.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The step in the words of the records, as Markdown.
    fn told(&self) -> String {
        let activities = self.activities.iter().map(|one| {
            let name = plain(one.text("name"));
            if one.id().is_empty() {
                name
            } else {
                format!("{name} ({})", plain(one.id()))
            }
        });
        let mut told = activities.collect::<Vec<_>>().join(" or ");
        if let Some(application) = self.application {
            told.extend([", in ", &plain(application)]);
        }
        told
    }
}

/// The names that a record may show: those that the records of the process have.
struct Known<'a> {
    /// The activities by the names that their events have in a log. Those of a process that
    /// describes a subprocess count too.
    activities: BTreeMap<&'a str, Vec<&'a Record>>,
    /// The systems and tools of the activities.
    applications: BTreeMap<&'a str, &'a str>,
}

impl<'a> Known<'a> {
    fn of(records: &'a Records, process: &Record) -> Self {
        let mut known = Self {
            activities: BTreeMap::new(),
            applications: BTreeMap::new(),
        };
        let all = activities(records, process);
        for &(activity, _) in &all {
            for name in activity.log_names() {
                known.activities.entry(name).or_default().push(activity);
            }
            let tools = activity.list("tool_bindings").iter();
            let tools = tools.filter_map(|binding| binding["tool"].as_str());
            let systems = records.targets(activity, "supported-by-system");
            let systems = systems.into_iter().map(|system| system.text("name"));
            let names = tools.chain(systems).map(|name| (name, name));
            known.applications.extend(names);
        }
        // An activity that was replaced does not make the name of the new one unclear
        let current = all.iter().filter(|(_, holds)| *holds);
        let current: BTreeSet<&str> = current.map(|(one, _)| one.path.as_str()).collect();
        let holds = |one: &&Record| current.contains(one.path.as_str());
        for activities in known.activities.values_mut() {
            if activities.iter().any(holds) {
                activities.retain(holds);
            }
        }
        known
    }
}

/// The activities of a process and of those that describe its subprocesses, and whether each one
/// still holds. What is inside something that is retired or replaced does not.
fn activities<'a>(records: &'a Records, process: &Record) -> Vec<(&'a Record, bool)> {
    let mut todo: VecDeque<_> = records.targets(process, "has-element").into();
    // It comes last, so that an activity that is also inside something current counts as that
    let mut past = VecDeque::new();
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    loop {
        let is_past = todo.is_empty();
        let next = if is_past { &mut past } else { &mut todo };
        let Some(activity) = next.pop_front() else {
            return found;
        };
        // An element that is named twice is still one
        if activity.kind() != "process-activity" || !seen.insert(activity.path.as_str()) {
            continue;
        }
        let holds = !is_past && activity.is_current();
        for inside in records.targets(activity, "decomposed-as") {
            let is_current = holds && inside.is_current();
            let later = if is_current { &mut todo } else { &mut past };
            later.extend(records.targets(inside, "has-element"));
        }
        found.push((activity, holds));
    }
}
