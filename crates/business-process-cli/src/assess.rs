//! `business-process assess`: whether to automate an activity.

use std::path::PathBuf;

use business_process_core::{AssessmentError, Records, assess};
use clap::Args;
use jiff::Timestamp;

use crate::{Stopped, write_new};

#[derive(Debug, Args)]
pub struct Assess {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the activity or decision
    #[arg(long, value_name = "ID")]
    activity: String,
    /// Also writes the assessment as a record into this new file
    #[arg(long, value_name = "NEW FILE")]
    out: Option<PathBuf>,
}

impl Assess {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let stopped = |error: AssessmentError| Stopped::new(&error.to_string(), error.fix(), 4);
        let found = assess(&records, &self.activity).map_err(stopped)?;
        if let Some(out) = &self.out {
            let now = Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default();
            let (_, text) = found.to_record(&records, now).map_err(stopped)?;
            write_new(out, &text)?;
        }
        Ok((format!("{:#}\n", found.to_json()), 0))
    }
}
