//! The `business-process` command.

mod import_log;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use business_process_core::{CheckError, Records, check_processes, evidence_strength};
use clap::{Parser, Subcommand};

/// Works with business processes that are recorded as MIF documents.
#[derive(Debug, Parser)]
#[command(name = "business-process", version)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Checks the records of a folder as a process: owners, evidence, order, tests of
    /// outcomes, the counts of runs, names from logs, and splits that close. It reads only. It does
    /// not check a record against its ontology.
    ///
    /// Exit status: 0 no problems, 1 problems, 2 wrong use, 4 the check could not run,
    /// 5 writing the result failed, for example to a closed pipe.
    Check {
        /// The folder with the records. Its subfolders are read too
        folder: PathBuf,
    },
    /// Says how strong the evidence of each element is: its name, the level that its record states,
    /// and the number of separate sources, counted from its evidence links. Tabs separate the three.
    ///
    /// Exit status: 0 done, 2 wrong use, 4 a record could not be read, 5 writing the result failed.
    Evidence {
        /// The folder with the records. Its subfolders are read too
        folder: PathBuf,
    },
    /// Prints the records of a folder as JSON, for a program that checks more. In `records`, for each
    /// one its `path`, its front matter as `data`, and in `targets` the file each link leads to, or null.
    /// In `entities`, those that no MIF record describes: the `path` that a target gives, the `id` and the
    /// `type`. If several files claim one, its path is its id, and its type is null. `problems` says what
    /// is wrong with the entities.
    ///
    /// Exit status: 0 done, 2 wrong use, 4 a record could not be read, 5 writing the result failed.
    Read {
        /// The folder with the records. Its subfolders are read too
        folder: PathBuf,
    },
    /// Counts an event log against the records of a process, and prints the counts as JSON: cases,
    /// events by activity, outcomes of decisions, and activities that the process does not have. With --out it
    /// also writes them as a record, which holds the address and the digest of the log.
    ///
    /// Exit status: 0 done, 1 done, but `notes` names something that was left out or looks wrong,
    /// 2 wrong use, 3 the file for the record is already there, 4 the log or a record could not be
    /// used, 5 writing the result failed. If that was the output only, the record is there.
    ImportLog(Box<import_log::ImportLog>),
}

/// Why a command stopped, as the person sees it, and the exit status.
struct Stopped {
    text: String,
    code: u8,
}

impl Stopped {
    fn new(problem: &str, fix: &str, code: u8) -> Self {
        Self {
            text: format!("Error: {}\n  Fix: {fix}\n", one_field(problem)),
            code,
        }
    }
}

impl From<CheckError> for Stopped {
    fn from(error: CheckError) -> Self {
        Self::new(&error.to_string(), fix(&error), 4)
    }
}

fn main() -> ExitCode {
    let result = match Arguments::parse().command {
        Command::Check { folder } => check(&folder).map_err(Stopped::from),
        Command::Evidence { folder } => {
            let records = Records::read(&folder).map_err(Stopped::from);
            records.map(|records| (evidence(&records), 0))
        },
        Command::Read { folder } => {
            let records = Records::read(&folder).map_err(Stopped::from);
            records.map(|records| (format!("{}\n", records.to_json()), 0))
        },
        Command::ImportLog(import) => import.run(),
    };
    match result {
        Ok((text, code)) => written(&mut std::io::stdout(), &text, code),
        Err(stopped) => written(&mut std::io::stderr(), &stopped.text, stopped.code),
    }
}

fn check(folder: &Path) -> Result<(String, u8), CheckError> {
    let records = Records::read(folder)?;
    let problems = check_processes(&records);
    let mut lines = problems.clone();
    lines.push(format!(
        "{} documents checked, {} problems\n",
        records.len(),
        problems.len()
    ));
    Ok((lines.join("\n"), u8::from(!problems.is_empty())))
}

fn evidence(records: &Records) -> String {
    let lines = evidence_strength(records).into_iter();
    let line = |s: business_process_core::Strength| {
        let level = if s.level.is_empty() {
            "nothing"
        } else {
            &s.level
        };
        format!(
            "{}\t{}\t{}\n",
            one_field(&s.element),
            one_field(level),
            s.sources
        )
    };
    lines.map(line).collect()
}

/// The text without tabs and line ends, which would be read as the end of the field.
fn one_field(text: &str) -> String {
    text.replace(char::is_control, " ")
}

fn is_not_text(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::InvalidData
}

fn fix(error: &CheckError) -> &'static str {
    match error {
        CheckError::NoRecords { .. } => "name a folder that holds MIF documents",
        CheckError::Read { source, .. } if is_not_text(source) => "save the file as UTF-8",
        CheckError::Id { .. } => "write the id as text, in quotes if it is a number",
        CheckError::Read { .. } => "check that the folder is there and that you may read it",
        _ => "correct the front matter; `mif-cli validate <file>` says more",
    }
}

/// Writes the text. A stream that cannot be written to is a failure, whatever the check found.
fn written(stream: &mut dyn Write, text: &str, code: u8) -> ExitCode {
    ExitCode::from(if stream.write_all(text.as_bytes()).is_ok() {
        code
    } else {
        5
    })
}
