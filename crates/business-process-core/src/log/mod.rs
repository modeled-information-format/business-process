//! Event logs: read as they are, and counted into the summary of a process run.

mod case;
mod error;
pub(crate) mod flow;
mod ocel;
mod outcome;
pub(crate) mod record;
mod summary;
mod xes;

use std::collections::BTreeSet;
use std::fmt::Write as _;

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use sha2::{Digest, Sha256};

pub use error::LogError;
pub use record::RunRecord;
pub use summary::{Question, Summary};

/// When an event happened.
#[derive(Clone, Copy, Debug)]
struct Time {
    moment: Timestamp,
    /// Whether the log names the zone. Without one the time is read as UTC.
    has_zone: bool,
}

/// One event, in the form that both log formats are brought into.
#[derive(Debug)]
struct Event {
    activity: String,
    time: Option<Time>,
    attributes: Vec<(String, String)>,
    /// The cases that the event belongs to, each one once.
    cases: BTreeSet<String>,
    /// False for a step on the way, such as the start of an activity that is completed later.
    complete: bool,
}

/// An event log: its events, the cases they belong to, and what in it could not be used.
#[derive(Debug)]
pub struct EventLog {
    format: &'static str,
    digest: String,
    /// What one case is, in words.
    case_is: String,
    events: Vec<Event>,
    /// What was found while reading, one sentence each.
    notes: Vec<String>,
}

impl EventLog {
    /// Reads an OCEL 2.0 log in JSON or a XES log. The content says which of the two it is.
    ///
    /// In an OCEL log the cases are the objects of one type. `case_type` names it; it can be left
    /// out where the events refer to one type only. In a XES log each trace is a case.
    ///
    /// # Errors
    ///
    /// Fails if the content is no such log, if the cases are not clear, or if there are none.
    pub fn parse(content: &[u8], case_type: Option<&str>) -> Result<Self, LogError> {
        let unsupported = |format| Err(LogError::Unsupported { format });
        if content.starts_with(b"SQLite format 3\0") {
            return unsupported("OCEL 2.0 as an SQLite database");
        }
        let packed: [&[u8]; 5] = [
            b"\x1f\x8b",
            b"PK\x03\x04",
            b"BZh",
            b"\xfd7zXZ\0",
            b"\x28\xb5\x2f\xfd",
        ];
        if packed.iter().any(|start| content.starts_with(start)) {
            return unsupported("a compressed log");
        }
        let text = std::str::from_utf8(content).map_err(|source| LogError::NotText { source })?;
        let text = text.trim_start_matches('\u{feff}');
        let digest = hex(&Sha256::digest(content));
        let log = if text.trim_start().starts_with('<') {
            xes::read(text, case_type, digest)?
        } else if !text.trim_start().starts_with(['{', '[']) {
            return Err(LogError::NotALog {
                reason: "it is neither JSON nor XML",
            });
        } else {
            ocel::read(text, case_type, digest)?
        };
        if log.events.iter().all(|e| e.cases.is_empty()) {
            return Err(LogError::NoCases);
        }
        Ok(log)
    }

    /// The digest of the content, as `sha256:` and 64 digits.
    pub fn digest(&self) -> String {
        format!("sha256:{}", self.digest)
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a text cannot fail
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The moment that a date and time stand for.
fn time(text: &str) -> Option<Time> {
    let text = text.trim();
    if let Ok(moment) = text.parse() {
        return Some(Time {
            moment,
            has_zone: true,
        });
    }
    // A zone that is only named, as in [Europe/Berlin], would be passed over
    let local: DateTime = (!text.contains('[')).then(|| text.parse().ok())??;
    let moment = TimeZone::UTC.to_timestamp(local).ok()?;
    Some(Time {
        moment,
        has_zone: false,
    })
}

/// A number and what it counts, such as "1 event" and "2 events".
pub(crate) fn count(number: usize, one: &str) -> String {
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {one}{more}")
}
