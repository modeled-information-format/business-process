//! Takes a process into the formats of other tools, and says what is lost on the way.

mod bpmn;
mod feel;
mod ids;
mod layout;
mod lost;
mod model;
mod text;
mod xml;

use serde_json::Value;

use crate::compare::definition;
use crate::{ReadBackError, Records};

/// A process in another format, and what of it that format could not carry.
#[derive(Debug)]
pub struct Exported {
    /// The file.
    pub text: String,
    /// What was drawn, what was drawn in another way, and what was lost, each with its records.
    pub report: Value,
}

/// The process as BPMN 2.0.2, with a drawing.
///
/// # Errors
///
/// Fails if the process is not named, and the records do not hold exactly one.
pub fn export_bpmn(records: &Records, process: Option<&str>) -> Result<Exported, ReadBackError> {
    let definition =
        definition(records, process).map_err(|known| ReadBackError::Process { known })?;
    let mut model = model::Model::new(records, definition);
    let text = bpmn::write(&mut model);
    Ok(Exported {
        text,
        report: lost::report(records, &model),
    })
}
