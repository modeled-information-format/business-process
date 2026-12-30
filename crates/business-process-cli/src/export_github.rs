//! `business-process export-github`: writes GitHub records as an event log.

use std::cell::Cell;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use business_process_core::{Answer, GitHub, GitHubError, Repository, export_github};
use clap::Args;
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::{Stopped, write_new};

#[derive(Debug, Args)]
pub struct ExportGitHub {
    /// A repository to read, as owner/name. Repeat it for more
    #[arg(long, required = true, value_name = "OWNER/NAME")]
    repo: Vec<Repository>,
    /// Reads what changed on this day or later, such as 2026-12-01. The day starts at midnight UTC
    #[arg(long, value_name = "DATE", value_parser = day)]
    since: Date,
    /// The new file for the log, OCEL 2.0 in JSON
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
}

impl ExportGitHub {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        // Reading can take minutes, so first see whether the result can be written
        write_new(&self.out, "")?;
        std::fs::remove_file(&self.out).map_err(|error| {
            let problem = format!("cannot write '{}': {error}", self.out.display());
            Stopped::new(&problem, "choose another folder", 5)
        })?;
        let since = TimeZone::UTC.to_timestamp(self.since.into()).ok();
        let since = since
            .filter(|since| *since <= Timestamp::now())
            .ok_or_else(|| {
                let problem = format!("the day {} has not come yet", self.since);
                Stopped::new(&problem, "give a day that has passed", 2)
            })?;
        let gh = Gh::default();
        let log = export_github(&gh, &self.repo, since).map_err(|e| {
            let code = if matches!(e, GitHubError::Program { .. }) {
                4
            } else {
                5
            };
            Stopped::new(&e.to_string(), e.fix(), code)
        })?;
        write_new(&self.out, &format!("{:#}\n", log.to_ocel()))?;
        let notes = log.notes();
        let mut text = format!(
            "{} written to {}, after {} requests to GitHub\n",
            log.size(),
            self.out.display(),
            gh.sent.get()
        );
        for note in &notes {
            text.extend([note, "\n"]);
        }
        Ok((text, u8::from(!notes.is_empty())))
    }
}

/// A day as it is typed. Jiff alone would also take a time, which it passes over, or the year 26.
fn day(text: &str) -> Result<Date, String> {
    let day = Date::strptime("%Y-%m-%d", text).ok();
    let day = day.filter(|day| day.to_string() == text);
    day.ok_or_else(|| "write the day as 2026-12-01".to_owned())
}

/// How often a request is sent if GitHub fails to answer it.
const TRIES: usize = 3;

/// After how many requests the number of them is said. An account has 5000 for an hour.
const SAID: usize = 50;

/// GitHub, by way of the `gh` program and the account that it is signed in with.
#[derive(Default)]
struct Gh {
    /// How many requests were sent.
    sent: Cell<usize>,
}

impl Gh {
    /// Sends one request, and says now and then how many there were.
    fn ask(&self, path: &str) -> Result<Answer, GitHubError> {
        self.sent.set(self.sent.get() + 1);
        if self.sent.get().is_multiple_of(SAID) {
            // Nobody may be there to read it
            let _ = writeln!(
                std::io::stderr(),
                "{} requests sent to GitHub",
                self.sent.get()
            );
        }
        ask(path)
    }
}

impl GitHub for Gh {
    fn get(&self, path: &str) -> Result<Answer, GitHubError> {
        for _ in 1..TRIES {
            match self.ask(path) {
                Err(error) if may_pass(&error) => std::thread::sleep(Duration::from_secs(1)),
                answer => return answer,
            }
        }
        self.ask(path)
    }
}

/// Whether the same request may succeed a moment later: after a fault of the server or of the
/// connection, for which there is no HTTP status.
fn may_pass(error: &GitHubError) -> bool {
    match error {
        GitHubError::Failed { reason, .. } => reason.contains("HTTP 5"),
        GitHubError::Refused { reason, .. } => !reason.contains("HTTP "),
        _ => false,
    }
}

/// Sends one request to read something.
fn ask(path: &str) -> Result<Answer, GitHubError> {
    let done = Command::new("gh")
        .args(["api", "--method", "GET", "--include", path])
        // Colors would make the answer unreadable
        .env("CLICOLOR_FORCE", "0")
        .env_remove("GH_FORCE_TTY")
        // Their output would hide what went wrong
        .env_remove("GH_DEBUG")
        .env_remove("DEBUG")
        .output()
        .map_err(|source| GitHubError::Program { source })?;
    let path = path.to_owned();
    if done.status.success() {
        return answer(&String::from_utf8_lossy(&done.stdout)).ok_or(GitHubError::Form { path });
    }
    let said = String::from_utf8_lossy(&done.stderr);
    // gh also prints hints for a person there
    let of_gh = said.lines().find(|line| line.starts_with("gh: "));
    let reason = of_gh.or_else(|| said.lines().next()).unwrap_or("no reason");
    let reason = reason.to_owned();
    Err(if reason.to_lowercase().contains("rate limit") {
        GitHubError::Limit
    } else if reason.contains("HTTP 404") {
        GitHubError::NotFound { path }
    } else if ["HTTP 422", "HTTP 5"]
        .iter()
        .any(|code| reason.contains(code))
    {
        GitHubError::Failed { path, reason }
    } else {
        GitHubError::Refused { path, reason }
    })
}

/// The answer in what `gh` prints: the lines of the header, an empty line, and the JSON.
fn answer(printed: &str) -> Option<Answer> {
    let (head, body) = (printed.split_once("\r\n\r\n")).or_else(|| printed.split_once("\n\n"))?;
    let has_next = head
        .lines()
        .any(|line| line.to_lowercase().starts_with("link:") && line.contains("rel=\"next\""));
    let body = serde_json::from_str(body).ok()?;
    Some(Answer { body, has_next })
}
