//! The `business-process` command.

mod ask;
mod assess;
mod check_action;
mod compare;
mod export;
mod export_github;
mod generate;
mod graph;
mod import_bpmn;
mod import_desktop;
mod import_log;
mod read_back;
mod replay;
mod runner;

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use business_process_core::{CheckError, Records, check_records, evidence_strength};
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
    /// Checks the records of a folder against their ontology, strictly, and as a process: owners,
    /// evidence, order, tests of outcomes, the counts of runs, names from logs, and splits that
    /// close. It reads only.
    ///
    /// Exit status: 0 no problems, 1 problems, 2 wrong use, 4 the check could not run,
    /// 5 writing the result failed, for example to a closed pipe.
    Check {
        /// The folder with the records. Its subfolders are read too
        folder: PathBuf,
        /// The folder with the ontologies that the records name, and all that these extend
        #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
        ontologies: PathBuf,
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
    /// Turns a short recording of work on a desktop into evidence: one `evidence-item` record for each
    /// recording, with the known activities in the order seen. It only reads a file that someone
    /// made on purpose, and refuses one that holds more than step names, times and applications, or
    /// anything outside the marks for the start and the end. Prints as JSON which links to add.
    ///
    /// Exit status: 0 done, 1 done, but a step or an application is not known or not clear, 2 wrong use,
    /// 3 the folder for the records is already there, 4 the recording, a record or an option could not be
    /// used, 5 writing failed. If that was the output only, the records are there.
    ImportDesktop(Box<import_desktop::ImportDesktop>),
    /// Compares the records of a process, as one source states it, with its other definitions and with
    /// the summaries of its runs. Prints the disagreements, what is not sure, what a record
    /// holds already, and what it did not compare, as JSON. A last line on the
    /// error output has the numbers. With --out it also writes the new disagreements as records.
    ///
    /// Exit status: 0 nothing to look at, 1 something to look at, 2 wrong use, 3 the folder for the
    /// records is already there, 4 a record or an option could not be used, 5 writing failed. If that
    /// was the output only, the records are there.
    Compare(compare::Compare),
    /// Tells the records of a process in plain sentences, as Markdown, for the people who do the work to
    /// correct. It ends with questions about what the records leave open. It reads only.
    ///
    /// Exit status: 0 done, 2 wrong use, 4 the process is not clear or a record could not be read,
    /// 5 writing the result failed.
    ReadBack(read_back::ReadBack),
    /// Says for one activity or decision whether to automate it, to assist the person, to simplify it
    /// first, or to leave it with a person, with the reasons that its records give. Prints JSON.
    /// With --out it also writes the assessment as a record. It advises, and a person decides.
    ///
    /// Exit status: 0 done, 2 wrong use, 3 the file for the record is already there, 4 a record
    /// could not be used, 5 writing failed. If that was the output only, the record is there.
    Assess(assess::Assess),
    /// Makes the files of an approved automation: `instructions.md` for whoever does the work,
    /// `workflow.json` with the order and the controls, and `tests.json`. Each names the version of the
    /// process and the digest of the records that it was made from. The same records always give the
    /// same bytes. With --check it says whether files that were made before are out of date.
    ///
    /// Exit status: 0 done, or up to date, 1 out of date, 2 wrong use, 3 the folder for the files is
    /// already there, 4 the automation is not ready or a record could not be used, 5 writing failed.
    Generate(generate::Generate),
    /// Says whether an automation may do one action now, by its approved control sheet and what
    /// happened before: permissions, order, inputs, approvals, stop rules and repeated work. A program
    /// that carries out the work asks this before each action, and acts only on status 0. Prints JSON,
    /// with the reason for a refusal and what to do then. It does nothing itself.
    ///
    /// Exit status: 0 allowed, 1 refused, 2 wrong use, 4 a record, the log or the action could not be
    /// used, so the action is not allowed, 5 writing failed, so the action is not allowed.
    CheckAction(check_action::CheckAction),
    /// Reads the log of an automation, and holds each action that was done against the approved
    /// records, as check-action would have. Prints the actions that were not as approved. With --out it
    /// writes them as a record of the run, which `compare` turns into disagreements.
    ///
    /// Exit status: 0 all as approved, 1 something was not, or it cannot be told, 2 wrong use, 3 the
    /// file for the record is already there, 4 a record or the log could not be used, 5 writing failed.
    Replay(replay::Replay),
    /// Carries out the workflow of an approved automation. A worker proposes the results of the work, the
    /// approved records decide on each action, and only the runner can use a tool. The tools are simulated: there is no
    /// way to a real one. It prints where each case stands, as JSON.
    ///
    /// Exit status: 0 every case has finished, or the decision was written, 1 a person is needed, 2 wrong use, 4 nothing was done,
    /// because something could not be used or does not fit, 5 writing failed, and the runner stopped at once.
    Runner(Box<runner::Run>),
    /// Answers a question about the records of a process: what comes next and when, the paths between
    /// two steps, who does which step, the processes inside a process, what a change affects, and which evidence
    /// supports a record. Each answer says which records it comes from. It reads only.
    ///
    /// Exit status: 0 answered, 1 there is no answer, or a note or a problem in the records stands beside
    /// it, 2 wrong use, 4 what was asked for is not there or a record could not be read, 5 writing
    /// the result failed.
    Ask(ask::Ask),
    /// Writes the records of a folder as one RDF graph in N-Triples, through their JSON-LD. The records are checked
    /// first, as `check` does, and if it finds a problem there is no graph. The same records give the same bytes.
    /// A last line on the error output has the numbers.
    ///
    /// Exit status: 0 done, 1 the check found problems and there is no graph, or the graph lacks what the
    /// error output names, 2 wrong use, 3 the file for the graph is already there, 4 a record, an ontology or
    /// the mappings could not be used, 5 writing the result failed.
    Graph(graph::Graph),
    /// Prints the JSON-LD context of an ontology: the address in RDF of each attribute and link that its records can
    /// have. It goes after the context of MIF, which knows none of them.
    ///
    /// Exit status: 0 done, 2 wrong use, 4 the ontologies could not be used, 5 writing the result failed.
    Context(graph::Context),
    /// Writes a process as BPMN 2.0.2 with a drawing, for any tool that reads BPMN. Prints as JSON
    /// what was drawn, what was drawn in another way than the records have it, and what was lost.
    ///
    /// Exit status: 0 done, 2 wrong use, 3 the file is already there, 4 the process is not clear or
    /// a record could not be read, 5 writing failed. If that was the output only, the file is there.
    ExportBpmn(export::Export),
    /// Writes the decisions of a process as DMN 1.6: a table for each that has tests, and a diagram.
    /// Prints as JSON what the file has, what it has in another way than the records, and what was lost.
    ///
    /// Exit status: as for `export-bpmn`.
    ExportDmn(export::Export),
    /// Takes the processes of a BPMN 2.0 file, from any tool, into draft records in a new folder. Prints
    /// as JSON what was read, what was read in another way than the file has it, what was left out, and
    /// every problem that `check` finds in the new records: a person still has to add what is missing.
    /// A last line on the error output has their number.
    ///
    /// Exit status: 0 done, whatever is missing, 2 wrong use, 3 the folder is already there, 4 the file,
    /// the ontologies or an option could not be used, 5 writing failed. If that was the output only, the records are there.
    ImportBpmn(import_bpmn::ImportBpmn),
    /// Reads the pull requests, workflow runs and releases of GitHub repositories, and writes them
    /// as an event log that import-log can count. It only reads from GitHub, through the `gh`
    /// program and the account that it is signed in with. It names what it left out.
    ///
    /// Exit status: 0 done, 1 done, but something was left out, 2 wrong use, 3 the file for the log
    /// is already there, 4 `gh` could not be started, 5 GitHub did not give everything, so there is
    /// no log, or writing failed.
    #[command(name = "export-github")]
    ExportGitHub(export_github::ExportGitHub),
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

    /// The file for the result is there, and it is not replaced.
    fn exists(path: &Path) -> Self {
        let fix = "name a new file, or remove the old one first";
        Self::new(&format!("'{}' is already there", path.display()), fix, 3)
    }
}

impl From<CheckError> for Stopped {
    fn from(error: CheckError) -> Self {
        Self::new(&error.to_string(), fix(&error), 4)
    }
}

fn main() -> ExitCode {
    let result = match Arguments::parse().command {
        Command::Check { folder, ontologies } => check(&folder, &ontologies).map_err(Stopped::from),
        Command::Evidence { folder } => {
            let records = Records::read(&folder).map_err(Stopped::from);
            records.map(|records| (evidence(&records), 0))
        },
        Command::Read { folder } => {
            let records = Records::read(&folder).map_err(Stopped::from);
            records.map(|records| (format!("{}\n", records.to_json()), 0))
        },
        Command::ImportLog(import) => import.run(),
        Command::ImportDesktop(import) => import.run(),
        Command::Compare(compare) => return with_summary(compare.run()),
        Command::ReadBack(read_back) => read_back.run(),
        Command::Assess(assess) => assess.run(),
        Command::Generate(generate) => generate.run(),
        Command::Replay(replay) => replay.run(),
        Command::Runner(runner) => runner.run(),
        Command::CheckAction(check) => check.run(),
        Command::Ask(ask) => ask.run(),
        Command::Graph(graph) => return graph.run(),
        Command::Context(context) => context.run(),
        Command::ExportBpmn(export) => export.run(business_process_core::export_bpmn),
        Command::ExportDmn(export) => export.run(business_process_core::export_dmn),
        Command::ImportBpmn(import) => return with_summary(import.run()),
        Command::ExportGitHub(export) => export.run(),
    };
    match result {
        Ok((text, code)) => written(&mut std::io::stdout(), &text, code),
        Err(stopped) => written(&mut std::io::stderr(), &stopped.text, stopped.code),
    }
}

/// Writes a result, and a line about it on the error output, so that a program can still read the result.
fn with_summary(result: Result<(String, String, u8), Stopped>) -> ExitCode {
    match result {
        Ok((text, summary, code)) => {
            let code = written(&mut std::io::stdout(), &text, code);
            let _ = writeln!(std::io::stderr(), "{summary}");
            code
        },
        Err(stopped) => written(&mut std::io::stderr(), &stopped.text, stopped.code),
    }
}

fn check(folder: &Path, ontologies: &Path) -> Result<(String, u8), CheckError> {
    let records = Records::read(folder)?;
    let problems = check_records(&records, ontologies)?;
    let mut lines: Vec<_> = problems.iter().map(|line| one_field(line)).collect();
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

/// The text without tabs and line ends, which would be read as the end of the field or the line.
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
        CheckError::Bundle(_) => "correct the configuration of the bundle that the message names",
        CheckError::NoOntologies { .. } | CheckError::Ontology(_) => {
            "name the folder of the ontologies with --ontologies, and correct what the message names"
        },
        CheckError::Id { .. } => "write the id as text, in quotes if it is a number",
        CheckError::Read { .. } => "check that the folder is there and that you may read it",
        _ => "correct the front matter; `mif-cli validate <file>` says more",
    }
}

/// The values of an option that takes two, two by two.
fn pairs(values: &[String]) -> Vec<(String, String)> {
    let (pairs, _) = values.as_chunks::<2>();
    pairs.iter().cloned().map(Into::into).collect()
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
        if error.kind() == ErrorKind::AlreadyExists {
            return Stopped::exists(path);
        }
        let fix = "check that the folder is there and that you may write to it";
        let problem = format!("cannot write '{}': {error}", path.display());
        Stopped::new(&problem, fix, 5)
    })
}

/// Writes files by their names into a new folder: all of them, or none.
fn new_folder(folder: &Path, files: &[(String, String)]) -> Result<(), Stopped> {
    if folder.exists() {
        return Err(Stopped::exists(folder));
    }
    std::fs::create_dir(folder).map_err(|error| {
        let problem = format!("cannot make '{}': {error}", folder.display());
        let fix = "check that the folder above it is there and that you may write to it";
        Stopped::new(&problem, fix, 5)
    })?;
    let mut made = Vec::new();
    for (name, text) in files {
        let file = folder.join(name);
        if let Err(stopped) = write_new(&file, text) {
            // Some of the files without the others would stop the next try
            for file in made {
                let _ = std::fs::remove_file(file);
            }
            let _ = std::fs::remove_dir(folder);
            return Err(stopped);
        }
        made.push(file);
    }
    Ok(())
}

/// Writes the text. A stream that cannot be written to is a failure, whatever the check found.
fn written(stream: &mut dyn Write, text: &str, code: u8) -> ExitCode {
    ExitCode::from(if stream.write_all(text.as_bytes()).is_ok() {
        code
    } else {
        5
    })
}

#[cfg(test)]
mod tests {
    use super::new_folder;

    #[test]
    fn if_one_file_cannot_be_written_none_is_left() {
        let folder = std::env::temp_dir().join(format!("new-folder-{}", std::process::id()));
        let record = |id: &str| (id.to_owned(), "text".to_owned());
        assert!(new_folder(&folder, &[record("DIS-1"), record("no/folder")]).is_err());
        assert!(!folder.exists());
    }
}
