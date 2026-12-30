//! `business-process runner`: carries out a workflow, and lets a person decide, stop and resume.

use std::path::{Path, PathBuf};

use business_process_core::{Answers, Asked, Person, RunError, Runner, Simulated, Source, Worker};
use clap::{Args, Subcommand};
use serde_json::Value;

use crate::Stopped;
use crate::check_action::{events, text};

#[derive(Debug, Args)]
pub struct Run {
    #[command(subcommand)]
    what: What,
}

/// Where the records and the log are.
#[derive(Debug, Args)]
struct Place {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The `entity_id` of the automation
    #[arg(long, value_name = "ID")]
    automation: String,
    /// The folder with the ontologies that the records name, and all that these extend
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// The file with what was done: one JSON object in each line, the oldest first. Only the runner writes it
    #[arg(long, value_name = "FILE")]
    log: PathBuf,
}

/// A decision on the action that waits.
#[derive(Debug, Args)]
struct Decision {
    #[command(flatten)]
    place: Place,
    /// The case that waits
    #[arg(long, value_name = "CASE")]
    case: String,
    /// The code of the action, as `show` gives it
    #[arg(long, value_name = "CODE")]
    code: String,
    /// The role in which you decide
    #[arg(long, value_name = "ROLE")]
    role: String,
}

#[derive(Debug, Subcommand)]
enum What {
    /// Begins the cases of --start, and goes on with every open one until each has ended, waits for a
    /// person, or is stopped. Start it again after a decision or a crash. The tools are simulated.
    Go {
        #[command(flatten)]
        place: Place,
        /// The `workflow.json` that `generate` made
        #[arg(long, value_name = "FILE")]
        workflow: PathBuf,
        /// The file with the answers of the simulated tools
        #[arg(long, value_name = "FILE")]
        tools: PathBuf,
        /// The file with the answers of the worker, or with the program to ask. It proposes the results of the work
        #[arg(long, value_name = "FILE")]
        worker: PathBuf,
        /// The file with the cases to begin: one JSON object in each line, with `case`, `after`, `outcome` and `known`
        #[arg(long, value_name = "FILE")]
        start: Option<PathBuf>,
    },
    /// Shows each case. For one that waits also the action, its code, and what the approver has to see.
    Show {
        #[command(flatten)]
        place: Place,
        /// Only this case
        #[arg(long, value_name = "CASE")]
        case: Option<String>,
    },
    /// Approves the action that waits. `go` does it then.
    Approve(Decision),
    /// Refuses the action that waits. The case is over, and a person has it.
    Deny(Decision),
    /// Stops one case, or everything. Nothing begins after this command has ended.
    Stop {
        #[command(flatten)]
        place: Place,
        /// Only this case
        #[arg(long, value_name = "CASE")]
        case: Option<String>,
    },
    /// Lets one case go on, or everything. `go` does it then.
    Resume {
        #[command(flatten)]
        place: Place,
        /// Only this case
        #[arg(long, value_name = "CASE")]
        case: Option<String>,
    },
    /// Takes a case out of the automation. A person does the rest.
    Take {
        #[command(flatten)]
        place: Place,
        /// The case
        #[arg(long, value_name = "CASE")]
        case: String,
    },
}

impl From<RunError> for Stopped {
    fn from(error: RunError) -> Self {
        let code = [4, 5][usize::from(error.is_write())];
        match error {
            RunError::Records(error) => error.into(),
            other => Self::new(&other.to_string(), other.fix(), code),
        }
    }
}

/// An error in the middle of a run. What was done until then is in the log, and a person is needed.
fn halted(error: RunError) -> Stopped {
    let code = if error.is_write() { 5 } else { 1 };
    Stopped {
        code,
        ..error.into()
    }
}

impl Place {
    fn source(&self) -> Source {
        Source {
            folder: self.folder.clone(),
            ontologies: self.ontologies.clone(),
            automation: self.automation.clone(),
        }
    }

    fn person(&self) -> Result<Person, Stopped> {
        Ok(Person::open(self.source(), &self.log)?)
    }

    /// Does what the person wants, and shows the case or all of them. That it was done is a success, whatever
    /// the cases still need.
    fn after(
        &self,
        case: Option<&str>,
        work: impl FnOnce(&mut Person) -> Result<(), RunError>,
    ) -> Result<(String, u8), Stopped> {
        let mut person = self.person()?;
        work(&mut person)?;
        Ok((shown(&person.show(case)?).0, 0))
    }
}

impl Decision {
    fn write(&self, is_approved: bool) -> Result<(String, u8), Stopped> {
        let case = Some(self.case.as_str());
        self.place.after(case, |person| {
            person.decide(&self.case, &self.code, &self.role, is_approved)
        })
    }
}

impl Run {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        match self.what {
            What::Go {
                place,
                workflow,
                tools,
                worker,
                start,
            } => {
                let mut uses = place.log.clone().into_os_string();
                uses.push(".uses");
                let tools = Simulated::new(&json(&tools)?, Path::new(&uses))?;
                let worker = worker_of(&json(&worker)?)?;
                let starts = start.map(|file| events(&file, &text(&file)?)).transpose()?;
                let workflow = text(&workflow)?;
                let mut runner =
                    Runner::open(place.source(), &workflow, &place.log, tools, worker)?;
                runner.begin(&starts.unwrap_or_default())?;
                // From here on, something may have been done
                runner.go().map_err(halted)?;
                Ok(shown(&runner.show().map_err(halted)?))
            },
            What::Show { place, case } => Ok(shown(&place.person()?.show(case.as_deref())?)),
            What::Approve(decision) => decision.write(true),
            What::Deny(decision) => decision.write(false),
            What::Stop { place, case } => {
                let case = case.as_deref();
                place.after(case, |person| person.stop(case))
            },
            What::Resume { place, case } => {
                let case = case.as_deref();
                place.after(case, |person| person.resume(case))
            },
            What::Take { place, case } => place.after(Some(&case), |person| person.take(&case)),
        }
    }
}

fn shown(found: &Value) -> (String, u8) {
    let code = u8::from(found["all_finished"] != true);
    (format!("{found:#}\n"), code)
}

/// The worker that the file names: answers that stand in it, or a program to ask.
fn worker_of(from: &Value) -> Result<Box<dyn Worker>, RunError> {
    if from["kind"] == "command" {
        return Ok(Box::new(Asked::new(from)?));
    }
    Ok(Box::new(Answers::new(from)?))
}

/// A file that holds one JSON value.
fn json(file: &Path) -> Result<Value, Stopped> {
    serde_json::from_str(&text(file)?).map_err(|error| {
        let problem = format!("'{}' is no JSON: {error}", file.display());
        Stopped::new(&problem, "write one JSON object", 4)
    })
}
