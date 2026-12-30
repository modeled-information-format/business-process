//! Why the records could not be read from GitHub.

/// Why the records could not be read from GitHub.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GitHubError {
    /// The name of a repository is not of the form `owner/name`.
    #[error("'{name}' is not the name of a repository")]
    Name {
        /// The name that was given.
        name: String,
    },
    /// The `gh` program could not be started.
    #[error("the program gh could not be started: {source}")]
    Program {
        /// The cause.
        source: std::io::Error,
    },
    /// GitHub has no such thing, or does not show it to this account.
    #[error("GitHub has no '{path}', or does not show it to you")]
    NotFound {
        /// What was asked for.
        path: String,
    },
    /// The account has made all the requests that GitHub allows for now.
    #[error("GitHub allows no more requests for now")]
    Limit,
    /// GitHub could not make the answer, for example because it is too large.
    #[error("GitHub could not make '{path}': {reason}")]
    Failed {
        /// What was asked for.
        path: String,
        /// What `gh` said.
        reason: String,
    },
    /// GitHub refused, or did not answer.
    #[error("GitHub did not give '{path}': {reason}")]
    Refused {
        /// What was asked for.
        path: String,
        /// What `gh` said.
        reason: String,
    },
    /// The answer is not in the form that GitHub documents.
    #[error("the answer to '{path}' is not in the form that was expected")]
    Form {
        /// What was asked for.
        path: String,
    },
}

impl GitHubError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Name { .. } => "write it as owner/name",
            Self::Program { .. } => "install gh from https://cli.github.com, and sign in",
            Self::NotFound { .. } => "check the name, and which account `gh auth status` shows",
            Self::Limit => {
                "wait until the time that `gh api rate_limit` shows as reset, or a few minutes if it shows that requests are left"
            },
            Self::Failed { .. } => "try again later, or with a later --since",
            Self::Refused { .. } => "check the connection and `gh auth status`, then try again",
            Self::Form { .. } => "check that `gh` talks to GitHub, then try again",
        }
    }
}
