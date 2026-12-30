//! `business-process export-bpmn`: writes a process as BPMN, and says what is lost.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use business_process_core::{Records, export_bpmn};
use clap::Args;

use crate::Stopped;

#[derive(Debug, Args)]
pub struct ExportBpmn {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The new BPMN file
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
    /// The `entity_id` of the process definition. Needed only if the folder holds several
    #[arg(long, value_name = "ID")]
    process: Option<String>,
}

impl ExportBpmn {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let made = export_bpmn(&records, self.process.as_deref())
            .map_err(|error| Stopped::new(&error.to_string(), error.fix(), 4))?;
        let failed = |error: std::io::Error| {
            if error.kind() == ErrorKind::AlreadyExists {
                return Stopped::exists(&self.out);
            }
            let problem = format!("cannot write '{}': {error}", self.out.display());
            Stopped::new(
                &problem,
                "name a file in a folder that is there and that you may write to",
                5,
            )
        };
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.out)
            .map_err(failed)?;
        if let Err(error) = file.write_all(made.text.as_bytes()) {
            drop(file);
            // Half a file is worse than none
            let _ = std::fs::remove_file(&self.out);
            return Err(failed(error));
        }
        Ok((format!("{:#}\n", made.report), 0))
    }
}
