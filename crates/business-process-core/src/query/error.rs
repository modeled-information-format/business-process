//! Why a question has no answer.

/// Why a question about the records of a process could not be answered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum QueryError {
    /// No record has this name.
    #[error("no record is named '{name}'{}", near(.close))]
    Unknown {
        /// What was asked for.
        name: String,
        /// Records with a similar name.
        close: Vec<String>,
    },
    /// Several records have this name.
    #[error("several records are named '{name}': {}", .all.join(", "))]
    Several {
        /// What was asked for.
        name: String,
        /// The records.
        all: Vec<String>,
    },
    /// The record is no step of a process.
    #[error("'{name}' is no step, but a {kind}")]
    NoStep {
        /// The record.
        name: String,
        /// Its type.
        kind: String,
    },
    /// The step has no outcome with this label.
    #[error("'{name}' has no outcome '{label}'; its outcomes: {known}")]
    Outcome {
        /// The step.
        name: String,
        /// What was asked for.
        label: String,
        /// The outcomes that it has.
        known: String,
    },
    /// It is not clear which process is meant.
    #[error("the process is not clear; the records hold: {known}")]
    Process {
        /// The process definitions of the records.
        known: String,
    },
}

impl QueryError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Unknown { .. } => {
                "give the entity_id, the address or the whole name of a record of the folder"
            },
            Self::Several { .. } => "give the entity_id of one of them",
            Self::NoStep { .. } => "name an activity, a decision or an event",
            Self::Outcome { .. } => "give the label of one of its outcomes",
            Self::Process { .. } => "name the entity_id of one definition with --process",
        }
    }
}

fn near(close: &[String]) -> String {
    if close.is_empty() {
        return String::new();
    }
    format!("; near to it: {}", close.join(", "))
}
