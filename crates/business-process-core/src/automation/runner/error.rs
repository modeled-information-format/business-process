//! Why the runner could not go on.

use std::path::{Path, PathBuf};

use crate::CheckError;
use crate::automation::{GenerateError, SheetError};

/// Why the runner could not go on. Nothing was done that the log does not show.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RunError {
    /// The records cannot be read.
    #[error(transparent)]
    Records(#[from] CheckError),
    /// The control sheet, the log or a file cannot be used.
    #[error(transparent)]
    Sheet(#[from] SheetError),
    /// The records give no workflow.
    #[error(transparent)]
    Generate(#[from] GenerateError),
    /// The workflow is not what the records give now.
    #[error("the workflow is out of date: the records give another one now")]
    OutOfDate,
    /// Another runner works with this log.
    #[error("another runner works with '{path}'", path = path.display())]
    Busy {
        /// The log.
        path: PathBuf,
    },
    /// A person's decision does not fit what waits.
    #[error("{reason}")]
    NoFit {
        /// What does not fit.
        reason: String,
    },
    /// A file cannot be read.
    #[error("cannot read '{path}': {source}", path = path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// The log cannot be written, so nothing more is done.
    #[error("cannot write '{path}': {source}", path = path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
}

impl RunError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Records(_) => "correct the records; `business-process check` says more",
            Self::Sheet(error) => error.fix(),
            Self::Generate(error) => error.fix(),
            Self::OutOfDate => {
                "look at what changed, approve the control sheet again, and make the files again with `generate`"
            },
            Self::Busy { .. } => "wait until it has ended",
            Self::NoFit { .. } => "look at the case with `runner show`",
            Self::Read { .. } => "check that the file is there and that you may read it",
            Self::Write { .. } => {
                "make room and check that you may write there; then start the runner again"
            },
        }
    }

    /// Whether writing failed.
    pub const fn is_write(&self) -> bool {
        matches!(self, Self::Write { .. })
    }

    pub(super) fn write(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::Write { path, source }
    }

    pub(super) fn read(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::Read { path, source }
    }

    pub(super) fn unusable(place: &str, reason: &str) -> Self {
        Self::Sheet(SheetError::Unusable {
            place: place.to_owned(),
            reason: reason.to_owned(),
        })
    }
}
