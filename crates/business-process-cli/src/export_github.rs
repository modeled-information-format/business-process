//! `business-process export-github`: writes GitHub records as an event log.

use std::path::PathBuf;
use std::process::Command;

use business_process_core::{GitHub, GitHubError, Repository, export_github};
use clap::Args;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::{Stopped, write_new};

#[derive(Debug, Args)]
pub struct ExportGitHub {
    /// A repository to read, as owner/name. Repeat it for more
    #[arg(long, required = true, value_name = "OWNER/NAME")]
    repo: Vec<Repository>,
    /// Reads what changed on this day or later, such as 2026-12-01. The day starts at midnight UTC
    #[arg(long, value_name = "DATE")]
    since: Date,
    /// The new file for the log, OCEL 2.0 in JSON
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
}

impl ExportGitHub {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        // Reading can take minutes, so say at once if the result could not be written
        if self.out.exists() {
            return Err(Stopped::exists(&self.out));
        }
        let folder = self.out.parent().filter(|f| !f.as_os_str().is_empty());
        if folder.is_some_and(|folder| !folder.is_dir()) {
            let problem = format!("the folder of '{}' is not there", self.out.display());
            return Err(Stopped::new(&problem, "make the folder first", 5));
        }
        let since = TimeZone::UTC.to_timestamp(self.since.into()).map_err(|_| {
            let problem = format!("the day {} is out of range", self.since);
            Stopped::new(&problem, "give a day that has passed", 2)
        })?;
        let log = export_github(&Gh, &self.repo, since).map_err(|e| {
            let code = if matches!(e, GitHubError::Program { .. }) {
                4
            } else {
                5
            };
            Stopped::new(&e.to_string(), e.fix(), code)
        })?;
        write_new(&self.out, &format!("{:#}\n", log.to_ocel()))?;
        let notes = log.notes();
        let mut text = format!("{} written to {}\n", log.size(), self.out.display());
        for note in &notes {
            text.extend([note, "\n"]);
        }
        Ok((text, u8::from(!notes.is_empty())))
    }
}

/// GitHub, by way of the `gh` program and the account that it is signed in with.
struct Gh;

impl GitHub for Gh {
    fn get(&self, path: &str) -> Result<serde_json::Value, GitHubError> {
        let done = Command::new("gh")
            .args(["api", "--method", "GET", path])
            .output()
            .map_err(|source| GitHubError::Program { source })?;
        let path = path.to_owned();
        if done.status.success() {
            return serde_json::from_slice(&done.stdout).map_err(|_| GitHubError::Form { path });
        }
        let said = String::from_utf8_lossy(&done.stderr);
        // gh also prints hints for a person there
        let of_gh = said.lines().find(|line| line.starts_with("gh: "));
        let reason = of_gh.or_else(|| said.lines().next()).unwrap_or("no reason");
        Err(if reason.to_lowercase().contains("rate limit") {
            GitHubError::Limit
        } else if reason.contains("HTTP 404") {
            GitHubError::NotFound { path }
        } else if ["HTTP 422", "HTTP 5"]
            .iter()
            .any(|code| reason.contains(code))
        {
            GitHubError::Failed {
                path,
                reason: reason.to_owned(),
            }
        } else {
            GitHubError::Refused {
                path,
                reason: reason.to_owned(),
            }
        })
    }
}
