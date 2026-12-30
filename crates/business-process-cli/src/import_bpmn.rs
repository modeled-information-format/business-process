//! `business-process import-bpmn`: takes the processes of a BPMN file into draft records.

use std::path::PathBuf;

use business_process_core::{BpmnImport, ImportError, Records, can_check, still_missing};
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
    /// The folder with the ontologies, for the check of the new records
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
}

impl ImportBpmn {
    /// The report, one line about it, and the exit status.
    pub fn run(self) -> Result<(String, String, u8), Stopped> {
        if self.out.exists() {
            return Err(Stopped::exists(&self.out));
        }
        // Before anything is written, as a second try would find the folder there
        can_check(&self.ontologies)?;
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
        let missing =
            Records::read(&self.out).and_then(|new| still_missing(&new, &self.ontologies));
        let missing = missing.map_err(|error| {
            let problem = format!(
                "the records are in '{}', but the check could not run: {error}",
                self.out.display()
            );
            Stopped::new(&problem, "run `business-process check` on that folder", 4)
        })?;
        let summary = format!(
            "The records are drafts. Problems that the check still finds: {}. See `still_missing`",
            missing.as_array().map_or(0, Vec::len)
        );
        let mut json = import.to_json();
        json["still_missing"] = missing;
        // JSON allows these signs as they are, but a terminal may obey them
        let shown = |sign: char| match sign {
            '\u{7f}'..='\u{9f}' => format!("\\u{:04x}", u32::from(sign)),
            _ => sign.to_string(),
        };
        let report = format!("{json:#}\n");
        let report: String = report.chars().map(shown).collect();
        Ok((report, summary, 0))
    }
}
