//! `business-process graph` and `business-process context`: a process as RDF.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use business_process_core::{GraphError, Records, graph, ontology_context};
use clap::Args;

use crate::{Stopped, fix, one_field, write_new, written};

#[derive(Debug, Args)]
pub struct Graph {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
    /// The folder with the ontologies that the records name, and all that these extend
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// A Turtle file with statements to add, such as the mappings of the ontology to outside vocabularies
    #[arg(long, value_name = "FILE")]
    mappings: Option<PathBuf>,
    /// A new file for the graph. Without it, the graph goes to the standard output
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct Context {
    /// The folder with the ontology, and all that it extends
    #[arg(long, value_name = "FOLDER", default_value = ".mif/ontologies")]
    ontologies: PathBuf,
    /// The id of the ontology
    #[arg(long, value_name = "ID", default_value = "business-process")]
    ontology: String,
}

fn stopped(error: &GraphError) -> Stopped {
    let advice = match error {
        GraphError::Check(error) => fix(error),
        other => other.fix(),
    };
    Stopped::new(&error.to_string(), advice, 4)
}

impl Graph {
    pub fn run(self) -> ExitCode {
        match self.made() {
            Ok((text, notes, code)) => {
                let code = written(&mut std::io::stdout(), &text, code);
                // Beside the result, so that a program can still read that
                let _ = std::io::stderr().write_all(notes.as_bytes());
                code
            },
            Err(stopped) => written(&mut std::io::stderr(), &stopped.text, stopped.code),
        }
    }

    /// What goes to the standard output, what stands beside it, and the exit status.
    fn made(self) -> Result<(String, String, u8), Stopped> {
        if let Some(out) = self.out.as_ref().filter(|out| out.exists()) {
            return Err(Stopped::exists(out));
        }
        let read = |file: &PathBuf| {
            std::fs::read_to_string(file).map_err(|error| {
                let problem = format!("cannot read '{}': {error}", file.display());
                let fix =
                    "check that the file is there, that you may read it, and that it is UTF-8";
                Stopped::new(&problem, fix, 4)
            })
        };
        let mappings = self.mappings.as_ref().map(read).transpose()?;
        let records = Records::read(&self.folder)?;
        let made = graph(&records, &self.ontologies, mappings.as_deref());
        let made = match made {
            Err(GraphError::Problems { problems }) => {
                let lines = problems.iter().map(|line| one_field(line) + "\n");
                let count = problems.len();
                let last = format!("There is no graph, because the check found {count} problems\n");
                return Ok((String::new(), lines.collect::<String>() + &last, 1));
            },
            made => made.map_err(|error| stopped(&error))?,
        };
        let lost = made
            .lost
            .iter()
            .map(|one| format!("Not in the graph: {}\n", one_field(one)));
        let notes = format!(
            "{}{} records, {} links, {} statements\n",
            lost.collect::<String>(),
            made.records,
            made.links,
            made.len()
        );
        let code = u8::from(!made.lost.is_empty());
        let text = made.to_text();
        let Some(out) = self.out else {
            return Ok((text, notes, code));
        };
        write_new(&out, &text)?;
        Ok((String::new(), notes, code))
    }
}

impl Context {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let context = ontology_context(&self.ontologies, &self.ontology);
        let context = context.map_err(|error| stopped(&error))?;
        Ok((format!("{context:#}\n"), 0))
    }
}
