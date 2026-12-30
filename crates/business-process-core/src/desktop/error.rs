//! Why a desktop sample was not turned into evidence.

use crate::LogError;

/// Why a desktop sample was not turned into evidence. No message holds a value from the recording,
/// because it can hold what the worker typed or whom the work is about.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DesktopError {
    /// The worker did not agree.
    #[error("the worker did not agree to take part")]
    NotAgreed,
    /// A person has to state this, and did not.
    #[error("{option} is empty")]
    Empty {
        /// The option.
        option: &'static str,
    },
    /// The `entity_id` cannot name the file of the record.
    #[error("--id '{id}' cannot be the name of a file")]
    FileName {
        /// The `entity_id`.
        id: String,
    },
    /// The `entity_id` starts or ends with a blank.
    #[error("--id '{id}' starts or ends with a blank")]
    BlankId {
        /// The `entity_id`.
        id: String,
    },
    /// Another record has the `entity_id`. Capitals do not count, because files are named after it.
    #[error("a record has the entity_id '{id}' already")]
    UsedId {
        /// The `entity_id`.
        id: String,
    },
    /// The day after which the recording has to be deleted is over.
    #[error("--delete-after is over: the recording should be gone already")]
    Kept,
    /// The recording ends later than now.
    #[error("{place} ends in the future")]
    Future {
        /// The recording.
        place: String,
    },
    /// The process that the recording shows is not clear.
    #[error(transparent)]
    Process(LogError),
    /// The file is not UTF-8 text.
    #[error("the file is not UTF-8 text")]
    NotText,
    /// The file refers to a document type, which could make a reader open other files.
    #[error("the file has a DOCTYPE line, which is not read")]
    DocumentType,
    /// The file is not valid XML.
    #[error("the file is not valid XML {place}")]
    Xml {
        /// Where, as far as the reader can tell.
        place: String,
    },
    /// The log names a version of XES that is not known.
    #[error("the file names a version of XES that is not known")]
    Version,
    /// The file is no XES log, or holds no recording.
    #[error("the file {reason}")]
    NoSample {
        /// What is wrong.
        reason: &'static str,
    },
    /// The file holds more than a sample may hold.
    #[error("{place} {what}")]
    More {
        /// The file, the recording or the event.
        place: String,
        /// What it holds.
        what: String,
    },
    /// An event lacks what every one must have.
    #[error("{place} has no {part}")]
    Incomplete {
        /// The event.
        place: String,
        /// What it lacks.
        part: &'static str,
    },
    /// The events or the marks of a recording are not in order.
    #[error("{place} {what}")]
    Marks {
        /// The recording or the event.
        place: String,
        /// What is wrong.
        what: &'static str,
    },
    /// The events are not in the order of their times.
    #[error("{place} is earlier than the event before it")]
    Order {
        /// The event.
        place: String,
    },
    /// There is nothing between the marks.
    #[error("{place} has no step between its marks")]
    NoStep {
        /// The recording.
        place: String,
    },
    /// The file holds a recording twice.
    #[error("{place} is the same as an earlier one")]
    Again {
        /// The recording.
        place: String,
    },
    /// The recording is not short.
    #[error("{place} is longer than {minutes} minutes")]
    TooLong {
        /// The recording.
        place: String,
        /// How long one may be.
        minutes: i64,
    },
    /// No step is one of the process.
    #[error("{place} shows no known activity: events {events}")]
    NothingKnown {
        /// The recording.
        place: String,
        /// The numbers of its events.
        events: String,
    },
}

impl DesktopError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::NotAgreed | Self::Kept => "do not use the recording, and delete it",
            Self::Empty { .. } => "state it; only a person can know it",
            Self::FileName { .. } => {
                "leave out slashes, backslashes and control characters. The names index and log are taken too: MIF uses them for pages that are no records"
            },
            Self::BlankId { .. } => "leave out the blank",
            Self::UsedId { .. } => "choose an entity_id that no record has",
            Self::Future { .. } => "correct the clock of the recorder, and record again",
            Self::Process(error) => error.fix(),
            Self::NotText => "save the recording as XES in UTF-8, not compressed",
            Self::DocumentType => "remove the DOCTYPE line from the file",
            Self::Xml { .. } => "export the recording again; it may have been cut short",
            Self::NoSample { .. } => "name a XES file in which each trace is one recording",
            Self::More { .. } => {
                "let the recorder write only the step name, the time and the application; do not use this file"
            },
            Self::Incomplete { .. } => {
                "let the recorder write a step name and a time with its zone, such as 2026-03-02T09:00:00+01:00, into each event, and export or record again; do not change this file"
            },
            Self::Marks { .. } => {
                "record again, from one 'Recording started' to one 'Recording ended'; do not cut or change this file"
            },
            Self::Version => "export the recording as XES 1.0, 2.0, 1849-2016 or 1849-2023",
            Self::Order { .. } => {
                "let the recorder export the events in the order of their times, and check its clock; do not change this file"
            },
            Self::NoStep { .. } => "record a part of the work in which something happens",
            Self::Again { .. } => "export each recording once",
            Self::TooLong { .. } => "record a shorter part of the work",
            Self::NothingKnown { .. } => {
                "look at these events in the recording. Add a name to log_names of its activity only if it holds nothing personal; else record again with other names"
            },
        }
    }
}
