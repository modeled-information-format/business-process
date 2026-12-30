//! Why there is no text.

/// Why the records of a process could not be told.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ReadBackError {
    /// The process is not clear.
    #[error("the process is not clear; the records hold: {known}")]
    Process {
        /// The process definitions of the records.
        known: String,
    },
}

impl ReadBackError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Process { .. } => "name the entity_id of one definition with --process",
        }
    }
}
