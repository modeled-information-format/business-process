//! Checks a set of MIF process records as a process, which no single record can show, and counts
//! event logs into run summaries. It also makes such a log from GitHub
//! records, turns short desktop samples into evidence, compares the sources of a process, tells it in plain sentences,
//! answers questions about it, turns it into an RDF graph, says whether to automate it, checks each
//! action of an automation, and carries out its workflow.

mod automation;
mod compare;
mod desktop;
mod entities;
mod error;
mod evidence;
mod exchange;
mod flow;
mod github;
mod graph;
mod log;
mod ontology;
mod outcomes;
mod parts;
mod query;
mod readback;
mod records;
mod rules;
mod runs;
mod splits;

pub use automation::{
    Answers, Asked, Assessment, AssessmentError, GenerateError, Person, Replay, Request, RunError,
    Runner, Sheet, SheetError, Simulated, Source, Verdict, Worker, assess, check_action, generate,
    replay,
};
pub use compare::{CompareError, Comparing, Comparison};
pub use desktop::{DesktopError, DesktopImport, DesktopSample, Statement};
pub use error::CheckError;
pub use evidence::{Strength, evidence_strength};
pub use exchange::{BpmnImport, Exported, ImportError, export_bpmn, export_dmn};
pub use flow::{Flow, Gateway, Step};
pub use github::{Answer, GitHub, GitHubError, GitHubLog, Repository, export_github};
pub use graph::{Graph, GraphError, graph, ontology_context};
pub use log::{EventLog, LogError, Question, RunRecord, Summary};
pub use ontology::{can_check, check_records, still_missing};
pub use query::{Found, Query, QueryError, Who, ask};
pub use readback::{Form, ReadBackError, read_back};
pub use records::Records;
pub use rules::check_processes;
pub use splits::check_splits;
