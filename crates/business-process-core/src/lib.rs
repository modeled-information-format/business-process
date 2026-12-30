//! Checks a set of MIF process records as a process: what no single record can show.

mod entities;
mod error;
mod evidence;
mod flow;
mod outcomes;
mod records;
mod rules;
mod runs;
mod splits;

pub use error::CheckError;
pub use evidence::{Strength, evidence_strength};
pub use flow::{Flow, Gateway, Step};
pub use records::Records;
pub use rules::check_processes;
pub use splits::check_splits;
