//! `business-process replay`: holds what an automation did against its approved records.

use std::path::PathBuf;

use business_process_core::{Records, RunRecord, Sheet, SheetError, check_records, replay};
use clap::Args;
use jiff::Timestamp;

use crate::check_action::{events, text};
use crate::{Stopped, write_new};

#[derive(Debug, Args)]
pub struct Replay {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the automation
    #[arg(long, value_name = "ID")]
    automation: String,
    /// The folder with the ontologies that the records name, and all that these extend
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// The log that the automation wrote, as `check-action` reads it
    #[arg(long, value_name = "FILE")]
    log: PathBuf,
    /// Only this case [default: all cases]
    #[arg(long, value_name = "CASE")]
    case: Option<String>,
    /// Also writes the result to this new file, as a `process-run` record that `compare` reads
    #[arg(long, value_name = "NEW FILE", requires = "id")]
    out: Option<PathBuf>,
    /// The `entity_id` of the new record
    #[arg(long, requires = "out")]
    id: Option<String>,
    /// The address of the log in the new record [default: the path as given]
    #[arg(long, value_name = "ADDRESS", requires = "out")]
    log_ref: Option<String>,
}

impl Replay {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let stopped = |error: SheetError| Stopped::new(&error.to_string(), error.fix(), 4);
        if let Some(problem) = check_records(&records, &self.ontologies)?.first() {
            let fix = "correct the records first; `business-process check` names all that is wrong";
            return Err(Stopped::new(problem, fix, 4));
        }
        let sheet = Sheet::find(&records, &self.automation).map_err(stopped)?;
        let content = text(&self.log)?;
        let log = events(&self.log, &content)?;
        let found = replay(&sheet, &log, self.case.as_deref()).map_err(stopped)?;
        if let (Some(out), Some(entity_id)) = (self.out, self.id) {
            let run = RunRecord {
                entity_id,
                log_ref: self
                    .log_ref
                    .unwrap_or_else(|| self.log.display().to_string()),
                // Without the fraction, and never in the future
                created: Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default(),
            };
            let record = found.to_record(&run, content.as_bytes());
            write_new(&out, &record.map_err(stopped)?)?;
        }
        let code = u8::from(!found.is_as_approved());
        Ok((format!("{:#}\n", found.to_json()), code))
    }
}
