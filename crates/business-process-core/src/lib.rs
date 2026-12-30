//! Checks a set of MIF process records as a process, which no single record can show, and counts
//! event logs into run summaries.

mod entities;
mod error;
mod evidence;
mod flow;
mod log;
mod outcomes;
mod records;
mod rules;
mod runs;
mod splits;

pub use error::CheckError;
pub use evidence::{Strength, evidence_strength};
pub use flow::{Flow, Gateway, Step};
pub use log::{EventLog, LogError, Question, RunRecord, Summary};
pub use records::Records;
pub use rules::check_processes;
pub use splits::check_splits;
