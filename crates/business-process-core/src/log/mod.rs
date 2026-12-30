//! Event logs: read as they are, and counted into the summary of a process run.

mod case;
mod error;
pub(crate) mod flow;
mod ocel;
mod outcome;
pub(crate) mod record;
mod skips;
pub(crate) mod summary;
mod xes;

use std::collections::BTreeSet;
use std::fmt::Write as _;

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use sha2::{Digest, Sha256};

pub use error::LogError;
pub use record::RunRecord;
pub use summary::{Question, Summary};

/// When an event happened.
#[derive(Clone, Copy, Debug)]
struct Time {
    moment: Timestamp,
    /// The last moment that the text can stand for. A date alone stands for a whole day.
    last: Timestamp,
    /// Whether the log names the zone. Without one the time is read as UTC.
    has_zone: bool,
}

impl Time {
    /// Whether this is before another time for certain.
    fn is_before(self, other: Self) -> bool {
        let are_alike = self.has_zone == other.has_zone;
        are_alike && self.last < other.moment
    }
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

/// The seconds that a text leaves open: those of a day, an hour, a minute, or none.
fn left_open(text: &str) -> i64 {
    let clock = text
        .split_once(['T', 't', ' '])
        .map_or("", |(_, clock)| clock);
    let clock = clock.split(['Z', 'z', '+', '-', '[', '.', ',']).next();
    let digits = clock.unwrap_or_default().bytes().filter(u8::is_ascii_digit);
    match digits.count() {
        0 => 24 * 60 * 60,
        1 | 2 => 60 * 60,
        3 | 4 => 60,
        _ => 0,
    }
}

/// The moment that a date and time stand for.
fn time(text: &str) -> Option<Time> {
    let text = text.trim();
    let time = |moment: Timestamp, has_zone| {
        let more = SignedDuration::from_secs(left_open(text)) - SignedDuration::from_nanos(1);
        let last = moment.checked_add(more).ok().filter(|last| *last > moment);
        Time {
            moment,
            last: last.unwrap_or(moment),
            has_zone,
        }
    };
    if let Ok(moment) = text.parse() {
        return Some(time(moment, true));
    }
    // A zone that is only named, as in [Europe/Berlin], would be passed over
    let local: DateTime = (!text.contains('[')).then(|| text.parse().ok())??;
    let moment = TimeZone::UTC.to_timestamp(local).ok()?;
    Some(time(moment, false))
}

/// A number and what it counts, such as "1 event" and "2 events".
pub(crate) fn count(number: usize, one: &str) -> String {
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {one}{more}")
}
