//! `business-process import-log`: counts an event log, and writes the counts as a record.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use business_process_core::{EventLog, LogError, Question, Records, RunRecord, Summary};
use clap::Args;
use jiff::Timestamp;

use crate::Stopped;

#[derive(Debug, Args)]
pub struct ImportLog {
    /// The log: OCEL 2.0 in JSON, or XES. It is only read
    log: PathBuf,
    /// The folder with the records of the process that the log shows
    #[arg(long, value_name = "FOLDER")]
    records: PathBuf,
    /// The `entity_id` of the process. Needed only if the folder holds several
    #[arg(long, value_name = "ID")]
    process: Option<String>,
    /// The type of object that is a case. Needed only if the events of an OCEL log refer to several
    #[arg(long, value_name = "TYPE")]
    case_type: Option<String>,
    /// Counts the outcomes of this decision, which the log holds in this attribute of its events.
    /// Repeat it for more decisions
    #[arg(long, num_args = 2, value_names = ["ID", "ATTRIBUTE"])]
    decision: Vec<String>,
    /// Lists the cases that have the first activity but not the second, in whatever order.
    /// Repeat it for more pairs
    #[arg(long, num_args = 2, value_names = ["ACTIVITY", "MISSING"])]
    without: Vec<String>,
    /// Also writes the counts to this new file, as a `process-run` record
    #[arg(long, value_name = "FILE", requires = "id")]
    out: Option<PathBuf>,
    /// The `entity_id` of the new record
    #[arg(long, requires = "out")]
    id: Option<String>,
    /// The version of the process that the runs followed, as `definition_version` has it. The log
    /// cannot show it, so without this option the record does not say it
    #[arg(long, value_name = "VERSION", requires = "out")]
    definition_version: Option<String>,
    /// The address of the log in the new record [default: the path as given]
    #[arg(long, value_name = "ADDRESS", requires = "out")]
    log_ref: Option<String>,
}

impl ImportLog {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let named = self.log.display().to_string();
        let stopped = |error: &LogError| {
            Stopped::new(&format!("cannot count '{named}': {error}"), error.fix(), 4)
        };
        let content = std::fs::read(&self.log).map_err(|error| {
            let fix = "check that the file is there and that you may read it";
            Stopped::new(&format!("cannot read '{named}': {error}"), fix, 4)
        })?;
        let log = EventLog::parse(&content, self.case_type.as_deref()).map_err(|e| stopped(&e))?;
        let records = Records::read(&self.records)?;
        let question = Question {
            process: self.process,
            decisions: pairs(&self.decision),
            without: pairs(&self.without),
            version: self.definition_version,
        };
        let summary = Summary::count(&log, &records, &question).map_err(|e| stopped(&e))?;
        if let (Some(out), Some(entity_id)) = (self.out, self.id) {
            let run = RunRecord {
                entity_id,
                log_ref: self.log_ref.unwrap_or_else(|| named.clone()),
                // Without the fraction, and never in the future
                created: Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default(),
            };
            write_new(&out, &summary.to_record(&run).map_err(|e| stopped(&e))?)?;
        }
        let code = u8::from(!summary.notes().is_empty());
        Ok((format!("{:#}\n", summary.to_json()), code))
    }
}

/// Writes a file that is not there yet.
fn write_new(path: &Path, text: &str) -> Result<(), Stopped> {
    let made = std::fs::File::create_new(path);
    let write = |mut file: std::fs::File| {
        let written = file.write_all(text.as_bytes());
        if written.is_err() {
            // Half a record would stop the next try and the checks
            let _ = std::fs::remove_file(path);
        }
        written
    };
    made.and_then(write).map_err(|error| {
        let path = path.display();
        if error.kind() == ErrorKind::AlreadyExists {
            let fix = "name a new file, or remove the old one first";
            Stopped::new(&format!("'{path}' is already there"), fix, 3)
        } else {
            let fix = "check that the folder is there and that you may write to it";
            Stopped::new(&format!("cannot write '{path}': {error}"), fix, 5)
        }
    })
}

fn pairs(values: &[String]) -> Vec<(String, String)> {
    let (pairs, _) = values.as_chunks::<2>();
    pairs.iter().cloned().map(Into::into).collect()
}
