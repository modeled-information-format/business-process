//! From the record of an activity to controlled automation: whether to automate it, what the
//! automation may do, and the files that it needs.

mod assess;
mod cases;
mod controls;
mod generate;
mod replay;
mod runner;
mod sheet;

pub use assess::{Assessment, AssessmentError, assess};
pub use controls::{Verdict, check_action};
pub use generate::{GenerateError, generate};
pub use replay::{Replay, replay};
pub use runner::{Answers, Asked, Person, Request, RunError, Runner, Simulated, Source, Worker};
pub use sheet::{Sheet, SheetError};
