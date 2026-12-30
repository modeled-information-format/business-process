//! `business-process compare`: finds where the sources of a process differ, and writes that as records.

use std::path::{Path, PathBuf};

use business_process_core::{CompareError, Comparing, Comparison, Records};
use clap::Args;
use jiff::Timestamp;

use crate::{Stopped, new_folder, pairs};

#[derive(Debug, Args)]
pub struct Compare {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the definition that the others are held against. Needed only if the
    /// folder holds several
    #[arg(long, value_name = "ID")]
    process: Option<String>,
    /// Another definition to compare. Repeat it for more [default: those with the same `process_key`]
    #[arg(long, value_name = "ID")]
    with: Vec<String>,
    /// Two records, one of each side, that are the same although their names differ. Repeat it for
    /// more pairs
    #[arg(long, num_args = 2, value_names = ["ID", "ID"])]
    same: Vec<String>,
    /// What is still left on both sides is not the same under other names
    #[arg(long)]
    rest_differs: bool,
    /// Also writes the new disagreements as records into this new folder
    #[arg(long, value_name = "NEW FOLDER")]
    out: Option<PathBuf>,
}

impl Compare {
    /// The result, a line that sums it up, and the exit status.
    pub fn run(self) -> Result<(String, String, u8), Stopped> {
        if let Some(out) = self.out.as_deref().filter(|out| out.exists()) {
            return Err(Stopped::exists(out));
        }
        let records = Records::read(&self.folder)?;
        let asked = Comparing {
            process: self.process,
            with: self.with,
            same: pairs(&self.same),
            rest_differs: self.rest_differs,
        };
        let stopped = |error: CompareError| Stopped::new(&error.to_string(), error.fix(), 4);
        let found = Comparison::of(&records, &asked).map_err(stopped)?;
        if let Some(out) = &self.out {
            // Without the fraction, and never in the future
            let now = Timestamp::from_second(Timestamp::now().as_second()).unwrap_or_default();
            write(out, &found.to_records(&records, now).map_err(stopped)?)?;
        }
        let code = u8::from(!found.is_quiet());
        Ok((format!("{:#}\n", found.to_json()), found.summary(), code))
    }
}

/// Writes the records into a new folder, if there are any.
pub fn write(folder: &Path, records: &[(String, String)]) -> Result<(), Stopped> {
    let name = |(id, text): &(String, String)| (format!("{}.md", id.to_lowercase()), text.clone());
    let files: Vec<(String, String)> = records.iter().map(name).collect();
    if files.is_empty() {
        return Ok(());
    }
    new_folder(folder, &files)
}
