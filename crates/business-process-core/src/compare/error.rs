//! Why sources could not be compared.

/// Why the sources of a process could not be compared.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CompareError {
    /// The first definition is not clear.
    #[error("the first definition is not clear; the records hold: {known}")]
    Process {
        /// The process definitions of the records.
        known: String,
    },
    /// Another definition cannot be compared.
    #[error("'{id}' cannot be compared: {reason}")]
    With {
        /// The name that was given.
        id: String,
        /// Why not.
        reason: &'static str,
    },
    /// Two records cannot be the same.
    #[error("'{one}' and '{other}' cannot be the same: {reason}")]
    Same {
        /// The first name that was given.
        one: String,
        /// The second one.
        other: String,
        /// Why not.
        reason: &'static str,
    },
    /// A new record would have the `entity_id` of another one.
    #[error("the new record would have the entity_id '{id}', which another record has")]
    Taken {
        /// The `entity_id`.
        id: String,
    },
}

impl CompareError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Process { .. } => "name the entity_id of one definition with --process",
            Self::With { .. } => "name the entity_id of another definition of the folder",
            Self::Same { .. } => {
                "name two records of one type by their entity_id, one of each side, and each only once"
            },
            Self::Taken { .. } => "give the other record an entity_id of its own",
        }
    }
}
