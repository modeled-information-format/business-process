//! `business-process ask`: answers a question about the records of a process.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use business_process_core::{Query, QueryError, Records, Who, ask};
use clap::{Args, Subcommand, ValueEnum};

use crate::Stopped;

#[derive(Debug, Args)]
pub struct Ask {
    #[command(subcommand)]
    question: Question,
    /// How to write the answer. Without it, pretty on a terminal and json elsewhere
    #[arg(long, value_enum, global = true)]
    format: Option<Format>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    /// Plain lines for a person. They can change with each version
    Pretty,
    /// One JSON document for a program
    Json,
}

#[derive(Debug, Args)]
struct Folder {
    /// The folder with the records. Its subfolders are read too
    folder: PathBuf,
}

#[derive(Debug, Subcommand)]
enum Question {
    /// What comes next after a step, and under which condition. It goes into a subprocess, and out of it
    /// again, and names the exceptions
    Next {
        #[command(flatten)]
        folder: Folder,
        /// The step: its `entity_id`, its address or its whole name
        #[arg(long, value_name = "NAME")]
        element: String,
        /// Only what follows if the decision has the outcome with this label
        #[arg(long, value_name = "LABEL")]
        outcome: Option<String>,
        /// How many steps to go on
        #[arg(long, value_name = "NUMBER", default_value_t = 1, value_parser = at_least_one)]
        steps: usize,
    },
    /// Every path from one step to another with its conditions, the shortest first. No path goes
    /// through a step twice, but it may end where it began. A subprocess of several activities can be passed
    /// once for each of them
    Paths {
        #[command(flatten)]
        folder: Folder,
        /// The first step: its `entity_id`, its address or its whole name
        #[arg(long, value_name = "NAME")]
        from: String,
        /// The last step
        #[arg(long, value_name = "NAME")]
        to: String,
        /// How many paths to give. A note says if there are more
        #[arg(long, value_name = "NUMBER", default_value_t = 20, value_parser = at_least_one)]
        limit: usize,
    },
    /// The steps of a process and of all processes inside it, with who does or decides each one
    Steps {
        #[command(flatten)]
        folder: Folder,
        /// The process. Needed only if the folder holds several that are not inside another one
        #[arg(long, value_name = "NAME")]
        process: Option<String>,
        /// Only the steps that this role, unit or system does or decides
        #[arg(long, value_name = "NAME", conflicts_with = "not_by")]
        by: Option<String>,
        /// Only the steps that others do or decide, and those whose performer is not stated
        #[arg(long, value_name = "NAME")]
        not_by: Option<String>,
    },
    /// The activities that a process of their own describes, at every level, with its steps
    Nested {
        #[command(flatten)]
        folder: Folder,
        /// The process. Needed only if the folder holds several that are not inside another one
        #[arg(long, value_name = "NAME")]
        process: Option<String>,
    },
    /// What a change to a step, a rule, a role, a system or any other record affects, and by which link or
    /// attribute
    Affects {
        #[command(flatten)]
        folder: Folder,
        /// The record that changes: its `entity_id`, its address or its whole name
        #[arg(long, value_name = "NAME")]
        element: String,
    },
    /// Which evidence supports a record: the sources with their exact words, what was counted, and who
    /// disagrees
    Evidence {
        #[command(flatten)]
        folder: Folder,
        /// The record: its `entity_id`, its address or its whole name
        #[arg(long, value_name = "NAME")]
        element: String,
    },
}

impl Ask {
    pub fn run(self) -> Result<(String, u8), Stopped> {
        let (folder, query) = self.question.split();
        let records = Records::read(Path::new(&folder))?;
        let stopped = |error: QueryError| Stopped::new(&error.to_string(), error.fix(), 4);
        let found = ask(&records, &query).map_err(stopped)?;
        let is_pretty = self.format.map_or_else(
            || std::io::stdout().is_terminal(),
            |format| format == Format::Pretty,
        );
        let text = if is_pretty {
            found.text()
        } else {
            format!("{:#}\n", found.to_json())
        };
        Ok((text, u8::from(!found.is_whole())))
    }
}

impl Question {
    fn split(self) -> (PathBuf, Query) {
        match self {
            Self::Next {
                folder,
                element,
                outcome,
                steps,
            } => {
                let query = Query::Next {
                    element,
                    outcome,
                    steps,
                };
                (folder.folder, query)
            },
            Self::Paths {
                folder,
                from,
                to,
                limit,
            } => (folder.folder, Query::Paths { from, to, limit }),
            Self::Steps {
                folder,
                process,
                by,
                not_by,
            } => {
                let who = match (by, not_by) {
                    (Some(name), _) => Who::By(name),
                    (None, Some(name)) => Who::NotBy(name),
                    (None, None) => Who::Everybody,
                };
                (folder.folder, Query::Steps { process, who })
            },
            Self::Nested { folder, process } => (folder.folder, Query::Nested { process }),
            Self::Affects { folder, element } => (folder.folder, Query::Affects { element }),
            Self::Evidence { folder, element } => (folder.folder, Query::Evidence { element }),
        }
    }
}

fn at_least_one(text: &str) -> Result<usize, String> {
    match text.parse() {
        Ok(0) | Err(_) => Err("give a whole number of 1 or more".to_owned()),
        Ok(number) => Ok(number),
    }
}
