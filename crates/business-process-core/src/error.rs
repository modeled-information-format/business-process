//! Why a check could not run.

use mif_frontmatter::FrontmatterError;
use mif_ontology::OntologyError;

/// Why the records could not be checked.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CheckError {
    /// A file or folder could not be read.
    #[error("cannot read '{path}': {source}")]
    Read {
        /// The file or folder.
        path: String,
        /// The cause.
        source: std::io::Error,
    },
    /// The front matter of a record is not valid.
    #[error("the front matter of '{path}' is not valid: {source}")]
    FrontMatter {
        /// The file.
        path: String,
        /// The cause.
        source: Box<FrontmatterError>,
    },
    /// The front matter of a record holds a value that JSON cannot hold.
    #[error("the front matter of '{path}' cannot be read as data: {source}")]
    Data {
        /// The file.
        path: String,
        /// The cause.
        source: serde_json::Error,
    },
    /// The `id` of a record is not text.
    #[error("the id of '{path}' is not text")]
    Id {
        /// The file.
        path: String,
    },
    /// The front matter of a record gives one name twice.
    #[error("the front matter of '{path}' states one name twice, such as 1 and '1'")]
    Repeated {
        /// The file.
        path: String,
    },
    /// The front matter of a record merges one part into another, which no MIF tool does.
    #[error("the front matter of '{path}' holds a merge with <<, which MIF tools do not read")]
    Merge {
        /// The file.
        path: String,
    },
    /// The ontologies cannot be used.
    #[error("the records cannot be held to their ontology: {0}")]
    Ontology(#[source] OntologyError),
    /// The configuration of a bundle cannot be used.
    #[error("the records cannot be held to their ontology: {0}")]
    Bundle(#[source] OntologyError),
    /// The folder of the ontologies holds none, so no record can be held to one.
    #[error("no ontologies in '{folder}'")]
    NoOntologies {
        /// The folder.
        folder: String,
    },
    /// The folder holds no record.
    #[error("no MIF documents in '{folder}'")]
    NoRecords {
        /// The folder.
        folder: String,
    },
}

impl From<OntologyError> for CheckError {
    fn from(error: OntologyError) -> Self {
        match error {
            OntologyError::Bundle(_) => Self::Bundle(error),
            _ => Self::Ontology(error),
        }
    }
}
