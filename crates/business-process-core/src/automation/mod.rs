//! From the record of an activity to controlled automation: whether to automate it.

mod assess;

pub use assess::{Assessment, AssessmentError, assess};
