//! `business-process read-back`: tells a process in plain sentences.

use std::path::PathBuf;

use business_process_core::{ReadBackError, Records, read_back};
use clap::Args;

use crate::Stopped;

#[derive(Debug, Args)]
pub struct ReadBack {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the process definition. Needed only if the folder holds several
    #[arg(long, value_name = "ID")]
    process: Option<String>,
}

impl ReadBack {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let stopped = |error: ReadBackError| Stopped::new(&error.to_string(), error.fix(), 4);
        let text = read_back(&records, self.process.as_deref()).map_err(stopped)?;
        Ok((text, 0))
    }
}
