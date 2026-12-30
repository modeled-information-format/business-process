//! `business-process import-desktop`: turns short desktop samples into evidence.

use std::path::PathBuf;

use business_process_core::{DesktopError, DesktopImport, DesktopSample, Records, Statement};
use clap::Args;
use jiff::Timestamp;
use jiff::civil::Date;

use crate::Stopped;
use crate::compare::write;

#[derive(Debug, Args)]
pub struct ImportDesktop {
    /// The recording: a XES file in the strict form that the reference page describes. It is only read
    recording: PathBuf,
    /// The folder with the records of the process that the recording shows
    #[arg(long, value_name = "FOLDER")]
    records: PathBuf,
    /// The `entity_id` of the process. Needed only if the folder holds several
    #[arg(long, value_name = "ID")]
    process: Option<String>,
    /// The new folder for the new records, one for each recording in the file
    #[arg(long, value_name = "NEW FOLDER")]
    out: PathBuf,
    /// The `entity_id` of the new record. If the file holds several recordings, a number follows it
    #[arg(long)]
    id: String,
    /// The address of the recording in the new record. A path can hold the name of a user, so there is
    /// no default
    #[arg(long, value_name = "ADDRESS")]
    source_ref: String,
    /// The role of the worker who made the recording, never a name
    #[arg(long, value_name = "ROLE")]
    informant_role: String,
    /// The legal basis for handling the recording. Agreement to take part is not one by itself
    #[arg(long, value_name = "TEXT")]
    legal_basis: String,
    /// Whether the worker agreed to take part. With `no`, the recording is not even opened
    #[arg(long, value_name = "ANSWER", value_parser = ["yes", "no", "not-applicable"])]
    participation_agreed: String,
    /// The classification of the recording under the scheme of the organization
    #[arg(long, value_name = "TEXT")]
    sensitivity: String,
    /// The day after which the recording has to be deleted, such as 2026-06-30. After that day the
    /// command refuses the recording, but it never deletes one
    #[arg(long, value_name = "DAY")]
    delete_after: Date,
}

impl ImportDesktop {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let stated = Statement {
            entity_id: self.id,
            source_ref: self.source_ref,
            informant_role: self.informant_role,
            legal_basis: self.legal_basis,
            participation_agreed: self.participation_agreed,
            sensitivity: self.sensitivity,
            delete_after: self.delete_after,
        };
        let stopped = |error: DesktopError| Stopped::new(&error.to_string(), error.fix(), 4);
        let now = Timestamp::now();
        stated.check(now).map_err(stopped)?;
        if self.out.exists() {
            return Err(Stopped::exists(&self.out));
        }
        let content = std::fs::read(&self.recording).map_err(|error| {
            let problem = format!("cannot read '{}': {error}", self.recording.display());
            let fix = "check that the file is there and that you may read it";
            Stopped::new(&problem, fix, 4)
        })?;
        let sample = DesktopSample::parse(&content).map_err(stopped)?;
        let records = Records::read(&self.records)?;
        let import = DesktopImport::new(&sample, &records, self.process.as_deref(), &stated, now);
        let import = import.map_err(stopped)?;
        // Without the fraction, and never in the future
        let created = Timestamp::from_second(now.as_second()).unwrap_or_default();
        write(&self.out, &import.to_records(created))?;
        let code = u8::from(!import.is_clear());
        Ok((format!("{:#}\n", import.to_json()), code))
    }
}
