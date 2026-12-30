//! Why there is no graph.

use mif_ontology::OntologyError;

use crate::CheckError;

/// Why the records could not be turned into a graph.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GraphError {
    /// The records could not be checked.
    #[error(transparent)]
    Check(#[from] CheckError),
    /// The check found problems.
    #[error("the records have {} problems, so there is no graph", .problems.len())]
    Problems {
        /// Each problem, with its file.
        problems: Vec<String>,
    },
    /// A record has no JSON-LD, or its JSON-LD no RDF.
    #[error("'{path}' cannot be turned into RDF: {reason}")]
    Record {
        /// The file.
        path: String,
        /// The cause.
        reason: String,
    },
    /// The context of MIF that comes with this program cannot be used.
    #[error("the JSON-LD context of MIF cannot be used: {0}")]
    Context(#[source] serde_json::Error),
    /// The mappings are not valid Turtle.
    #[error("the mappings cannot be used: {0}")]
    Mappings(String),
    /// The graph does not hold what the records hold.
    #[error(
        "the graph has {records} records and {links} links, but the folder has {all_records} and {all_links}"
    )]
    Count {
        /// The records in the graph.
        records: usize,
        /// The links in the graph.
        links: usize,
        /// The records of the folder.
        all_records: usize,
        /// The links of the folder.
        all_links: usize,
    },
}

impl From<OntologyError> for GraphError {
    fn from(error: OntologyError) -> Self {
        Self::Check(error.into())
    }
}

impl GraphError {
    /// What to do about it. The command has its own advice for an error of the check.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Check(_) | Self::Problems { .. } => {
                "correct the records; `business-process check` names each problem"
            },
            Self::Record { .. } => "correct the front matter; `mif-cli validate <file>` says more",
            Self::Mappings(_) => "correct the file, or leave the option out",
            Self::Context(_) | Self::Count { .. } => {
                "report this, because it is a fault of the program"
            },
        }
    }
}
