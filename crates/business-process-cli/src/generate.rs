//! `business-process generate`: instructions, workflow and tests of an automation.

use std::path::PathBuf;

use business_process_core::{Records, Sheet, check_records, generate};
use clap::Args;

use crate::{Stopped, new_folder};

#[derive(Debug, Args)]
#[command(group = clap::ArgGroup::new("what").required(true).args(["out", "check"]))]
pub struct Generate {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the automation
    #[arg(long, value_name = "ID")]
    automation: String,
    /// The folder with the ontologies that the records name, and all that these extend
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// Writes the files into this new folder
    #[arg(long, value_name = "NEW FOLDER")]
    out: Option<PathBuf>,
    /// Says whether the files in this folder are still what the records give
    #[arg(long, value_name = "FOLDER")]
    check: Option<PathBuf>,
}

impl Generate {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let records = Records::read(&self.folder)?;
        let sheet = Sheet::find(&records, &self.automation);
        let sheet = sheet.map_err(|error| Stopped::new(&error.to_string(), error.fix(), 4))?;
        let made = generate(&sheet, &check_records(&records, &self.ontologies)?);
        if let Some(folder) = &self.check {
            // Records that give nothing any more make the files out of date as well
            let made = match made {
                Ok(made) => made,
                Err(error) => return Ok((format!("out of date: {error}\n"), 1)),
            };
            let differs = |(name, text): &&(&str, String)| {
                std::fs::read(folder.join(name)).ok().as_deref() != Some(text.as_bytes())
            };
            let old: Vec<&str> = made.iter().filter(differs).map(|(name, _)| *name).collect();
            return Ok(if old.is_empty() {
                (format!("up to date with {}\n", sheet.made_from()), 0)
            } else {
                (format!("out of date: {}\n", old.join(", ")), 1)
            });
        }
        let made = made.map_err(|error| Stopped::new(&error.to_string(), error.fix(), 4))?;
        let folder = self.out.unwrap_or_default();
        let files: Vec<(String, String)> = made
            .into_iter()
            .map(|(name, text)| (name.to_owned(), text))
            .collect();
        new_folder(&folder, &files)?;
        let names: Vec<String> = files.iter().map(|(name, _)| format!("{name}\n")).collect();
        Ok((names.concat(), 0))
    }
}
