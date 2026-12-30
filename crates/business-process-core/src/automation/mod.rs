//! From the record of an activity to controlled automation: whether to automate it, and what the
//! automation may do.

mod assess;
mod controls;
mod sheet;

pub use assess::{Assessment, AssessmentError, assess};
pub use controls::{Verdict, check_action};
pub use sheet::{Sheet, SheetError};
