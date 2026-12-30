//! Why a log could not be counted.

/// Why a log could not be counted.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LogError {
    /// The log is in a form that is not read.
    #[error("this is {format}, which is not read")]
    Unsupported {
        /// The form.
        format: &'static str,
    },
    /// The log is not UTF-8 text.
    #[error("the log is not UTF-8 text: {source}")]
    NotText {
        /// The cause.
        source: std::str::Utf8Error,
    },
    /// The log is not valid JSON.
    #[error("the log is not valid JSON: {source}")]
    Json {
        /// The cause.
        source: serde_json::Error,
    },
    /// The log is not valid XML.
    #[error("the log is not valid XML: {source}")]
    Xml {
        /// The cause.
        source: roxmltree::Error,
    },
    /// The log refers to a document type, which could make a reader open other files.
    #[error("the log has a DOCTYPE line, which is not read")]
    DocumentType,
    /// The `entity_id` for the new record cannot be used.
    #[error("'{id}' cannot be the entity_id of the new record: {reason}")]
    EntityId {
        /// The `entity_id`.
        id: String,
        /// Why not.
        reason: &'static str,
    },
    /// The address of the log is empty.
    #[error("the address of the log is empty")]
    NoAddress,
    /// The content is neither an OCEL 2.0 nor a XES log.
    #[error("this is no event log: {reason}")]
    NotALog {
        /// What is missing.
        reason: &'static str,
    },
    /// An event or object lacks what every one must have.
    #[error("{item} has no {part}")]
    Incomplete {
        /// The event or object, by its place in the log.
        item: String,
        /// What it lacks.
        part: &'static str,
    },
    /// Two events or two objects have the same id.
    #[error("two {items} have the id '{id}'")]
    Repeated {
        /// Events or objects.
        items: &'static str,
        /// The id.
        id: String,
    },
    /// The type of object that is a case is not clear.
    #[error("the type of object that is a case is not clear; the events refer to: {known}")]
    CaseType {
        /// The types that the events refer to.
        known: String,
    },
    /// A type of object was named for a log that has none.
    #[error("a XES log has no types of objects: each trace is a case")]
    NoCaseType,
    /// No event belongs to a case.
    #[error("no event belongs to a case")]
    NoCases,
    /// The process that the log shows is not clear.
    #[error("the process is not clear; the records hold: {known}")]
    Process {
        /// The process definitions of the records.
        known: String,
    },
    /// The records do not hold the version that the runs are said to have followed, nor a newer one.
    #[error(
        "the runs cannot have followed version '{version}': the process in the records has another version that is not newer, or none"
    )]
    Version {
        /// The version that was given.
        version: String,
    },
    /// The outcomes of a decision cannot be counted.
    #[error("the outcomes of '{id}' cannot be counted: {reason}")]
    Decision {
        /// The name that was given for the decision.
        id: String,
        /// Why not.
        reason: &'static str,
    },
    /// An activity was named that neither the log nor the process has.
    #[error("neither the log nor the process has an activity '{name}'")]
    Activity {
        /// The name.
        name: String,
    },
}

impl LogError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Unsupported { .. } => {
                "export the log as OCEL 2.0 in JSON or as XES, and unpack it first"
            },
            Self::NotText { .. } => "save the log as UTF-8",
            Self::Json { .. } | Self::Xml { .. } => {
                "export the log again; it may have been cut short"
            },
            Self::DocumentType => "remove the DOCTYPE line from the log",
            Self::EntityId { .. } => "choose an entity_id that no record has",
            Self::NoAddress => "give the address with --log-ref, or leave the option out",
            Self::NotALog { .. } => "name an OCEL 2.0 log in JSON or a XES log",
            Self::Incomplete { .. } | Self::Repeated { .. } => {
                "correct the export: the counts would be wrong"
            },
            Self::CaseType { .. } => "name one of these types with --case-type",
            Self::NoCaseType => "leave out --case-type",
            Self::NoCases => "check that the export holds the links from events to their cases",
            Self::Process { .. } => "name the entity_id of one process with --process",
            Self::Decision { .. } => {
                "name an exclusive split of the process once, correct its records, or leave it out"
            },
            Self::Version { .. } => {
                "write it as definition_version has it in the record of the process, or leave the option out"
            },
            Self::Activity { .. } => "write the name as it is in the log or in the records",
        }
    }
}
