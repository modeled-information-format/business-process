//! Checks a set of MIF process records as a process, which no single record can show, and counts
//! event logs into run summaries. It also makes such a log from GitHub
//! records, and compares the sources of a process.

mod compare;
mod entities;
mod error;
mod evidence;
mod flow;
mod github;
mod log;
mod ontology;
mod outcomes;
mod parts;
mod records;
mod rules;
mod runs;
mod splits;

pub use compare::{CompareError, Comparing, Comparison};
pub use error::CheckError;
pub use evidence::{Strength, evidence_strength};
pub use flow::{Flow, Gateway, Step};
pub use github::{Answer, GitHub, GitHubError, GitHubLog, Repository, export_github};
pub use log::{EventLog, LogError, Question, RunRecord, Summary};
pub use ontology::check_records;
pub use records::Records;
pub use rules::check_processes;
pub use splits::check_splits;
