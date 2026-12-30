//! `business-process import-bpmn`: takes the processes of a BPMN file into draft records.

use std::path::PathBuf;

use business_process_core::{BpmnImport, ImportError};
use clap::Args;
use jiff::Timestamp;

use crate::Stopped;
use crate::compare::write;

#[derive(Debug, Args)]
pub struct ImportBpmn {
    /// The BPMN file. It is only read
    file: PathBuf,
    /// The new folder for the records
    #[arg(long, value_name = "NEW FOLDER")]
    out: PathBuf,
    /// The `entity_id` of the new record that stands for the file as evidence
    #[arg(long)]
    id: String,
    /// The address of the file, as the records name it. A path can hold the name of a user, so there
    /// is no default
    #[arg(long, value_name = "ADDRESS")]
    source_ref: String,
}

impl ImportBpmn {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        if self.out.exists() {
            return Err(Stopped::exists(&self.out));
        }
        let content = std::fs::read(&self.file).map_err(|error| {
            let problem = format!("cannot read '{}': {error}", self.file.display());
            let fix = "check that the file is there and that you may read it";
            Stopped::new(&problem, fix, 4)
        })?;
        let stopped = |error: ImportError| Stopped::new(&error.to_string(), error.fix(), 4);
        let import = BpmnImport::parse(&content).map_err(stopped)?;
        // Without the fraction, and never in the future
        let created = Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default();
        let records = import.to_records(&self.id, &self.source_ref, created);
        write(&self.out, &records.map_err(stopped)?)?;
        // JSON allows these signs as they are, but a terminal may obey them
        let shown = |sign: char| match sign {
            '\u{7f}'..='\u{9f}' => format!("\\u{:04x}", u32::from(sign)),
            _ => sign.to_string(),
        };
        let report = format!("{:#}\n", import.to_json());
        let report: String = report.chars().map(shown).collect();
        Ok((report, 0))
    }
}
