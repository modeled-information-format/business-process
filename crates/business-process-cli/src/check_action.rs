//! `business-process check-action`: whether an automation may do one action now.

use std::path::{Path, PathBuf};

use business_process_core::{Records, Sheet, SheetError, check_action, check_records};
use clap::Args;
use serde_json::Value;

use crate::Stopped;

#[derive(Debug, Args)]
pub struct CheckAction {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the automation
    #[arg(long, value_name = "ID")]
    automation: String,
    /// The folder with the ontologies that the records name, and all that these extend
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// The file with what the automation did before: one JSON object in each line, the oldest first
    #[arg(long, value_name = "FILE")]
    log: PathBuf,
    /// The file with the action, as a JSON object
    #[arg(long, value_name = "FILE")]
    action: PathBuf,
}

impl CheckAction {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let stopped = |error: SheetError| Stopped::new(&error.to_string(), error.fix(), 4);
        let sheet = Sheet::find(&records, &self.automation).map_err(stopped)?;
        let problems = check_records(&records, &self.ontologies)?;
        let log = events(&self.log, &text(&self.log)?)?;
        let action = json(&self.action, &text(&self.action)?, 1)?;
        let verdict = check_action(&sheet, &problems, &log, &action).map_err(stopped)?;
        let code = u8::from(!verdict.is_allowed());
        Ok((format!("{:#}\n", verdict.to_json()), code))
    }
}

/// The events of a log, one in each line. An empty line holds none.
pub fn events(file: &Path, text: &str) -> Result<Vec<Value>, Stopped> {
    let lines = text.lines().enumerate();
    let lines = lines.filter(|(_, line)| !line.trim().is_empty());
    lines
        .map(|(number, line)| json(file, line, number + 1))
        .collect()
}

pub fn text(file: &Path) -> Result<String, Stopped> {
    std::fs::read_to_string(file).map_err(|error| {
        let problem = format!("cannot read '{}': {error}", file.display());
        let fix = "check that the file is there and that you may read it";
        Stopped::new(&problem, fix, 4)
    })
}

fn json(file: &Path, text: &str, line: usize) -> Result<Value, Stopped> {
    serde_json::from_str(text).map_err(|error| {
        let problem = format!("'{}' from line {line} is no JSON: {error}", file.display());
        Stopped::new(&problem, "write one JSON object", 4)
    })
}
