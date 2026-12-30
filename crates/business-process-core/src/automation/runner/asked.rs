//! A worker that asks another program, for example one that asks a model.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::Value;

use super::RunError;
use super::worker::{Request, Worker};

const PLACE: &str = "the worker";
/// How long an answer may take at most.
const SECONDS: u64 = 120;
/// How long an answer may be at most.
const BYTES: u64 = 1024 * 1024;

/// Starts a program for each question, in an empty folder. It gets the question as JSON on its standard
/// input, and none of the variables of the environment but `PATH` and those that the file names.
#[derive(Debug)]
pub struct Asked {
    program: Vec<String>,
    environment: Vec<String>,
    limit: Duration,
}

impl Asked {
    /// Reads which program to ask.
    ///
    /// # Errors
    ///
    /// Fails if a part has a wrong form.
    pub fn new(from: &Value) -> Result<Self, RunError> {
        let wrong = |reason: &str| Err(RunError::unusable(PLACE, reason));
        let Some(program) = texts(&from["command"]).filter(|all| !all.is_empty()) else {
            return wrong("needs `command`: the program and its arguments, as a list of texts");
        };
        let environment = &from["environment"];
        let Some(environment) = texts(environment).or_else(|| environment.is_null().then(Vec::new))
        else {
            return wrong("has an `environment` that is no list of names");
        };
        let seconds = &from["seconds"];
        let seconds = if seconds.is_null() {
            Some(SECONDS)
        } else {
            seconds.as_u64()
        };
        let Some(seconds) = seconds.filter(|seconds| (1..=SECONDS).contains(seconds)) else {
            return wrong("has `seconds` that are no whole number from 1 to 120");
        };
        Ok(Self {
            program,
            environment,
            limit: Duration::from_secs(seconds),
        })
    }

    fn start(&self, folder: &Empty) -> std::io::Result<Child> {
        let name = self.program.first().map_or("", String::as_str);
        let mut command = Command::new(name);
        command.args(self.program.iter().skip(1));
        command.current_dir(&folder.0).env_clear();
        for name in self.environment.iter().map(String::as_str).chain(["PATH"]) {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        // Its own group, so that what it started can be ended with it
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        command.spawn()
    }
}

impl Worker for Asked {
    fn propose(&mut self, request: &Request) -> Result<String, String> {
        let folder = Empty::new().map_err(|error| format!("no empty folder: {error}"))?;
        let mut child = self
            .start(&folder)
            .map_err(|error| format!("the program did not start: {error}"))?;
        let question = request.about.to_string();
        if let Some(mut input) = child.stdin.take() {
            // It may end without reading. Then its answer decides
            std::thread::spawn(move || input.write_all(question.as_bytes()));
        }
        let (send, receive) = mpsc::channel();
        if let Some(output) = child.stdout.take() {
            std::thread::spawn(move || {
                let mut answer = Vec::new();
                let read = output.take(BYTES + 1).read_to_end(&mut answer);
                send.send(read.map(|_| answer))
            });
        }
        let answer = receive.recv_timeout(self.limit);
        let is_late = answer.is_err();
        let is_long = matches!(&answer, Ok(Ok(answer)) if answer.len() as u64 > BYTES);
        if is_late || is_long {
            end(&mut child);
        }
        let status = child.wait().map_err(|error| error.to_string())?;
        // Nothing that it started goes on without it
        end(&mut child);
        let answer = match answer {
            Err(_) => return Err("the answer came too late".to_owned()),
            Ok(_) if is_long => return Err("the answer is too long".to_owned()),
            Ok(answer) => answer.map_err(|error| error.to_string())?,
        };
        if !status.success() {
            return Err(format!("the program failed: {status}"));
        }
        String::from_utf8(answer).map_err(|_| "the answer is no text".to_owned())
    }
}

/// Ends the program and all that it started.
fn end(child: &mut Child) {
    #[cfg(unix)]
    {
        let group = format!("-{}", child.id());
        let mut kill = Command::new("/bin/kill");
        kill.args(["-KILL", "--", &group]);
        let _ = kill.stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
}

/// An empty folder, which goes away with its content.
struct Empty(PathBuf);

impl Empty {
    fn new() -> std::io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("business-process-{}-{count}", std::process::id());
        let path = std::env::temp_dir().join(name);
        // Fails if it is there, because it might not be empty then
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Empty {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn texts(from: &Value) -> Option<Vec<String>> {
    let all = from.as_array()?.iter();
    all.map(|one| one.as_str().map(ToOwned::to_owned)).collect()
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Instant;

    fn ask(script: &str, more: &Value) -> Result<String, String> {
        let mut from = json!({"command": ["/bin/sh", "-c", script]});
        let more = more.as_object().unwrap().clone();
        from.as_object_mut().unwrap().extend(more);
        let about = json!({"step": "the question"});
        Asked::new(&from).unwrap().propose(&Request { about })
    }

    #[test]
    fn the_program_gets_the_question_and_nothing_else() {
        assert_eq!(
            ask("cat", &json!({})).unwrap(),
            r#"{"step":"the question"}"#
        );
        assert_eq!(ask("ls -A | wc -l | tr -d ' '", &json!({})).unwrap(), "0\n");
        // Cargo sets this one for each test, as a login could be set
        let look = "echo ${CARGO_PKG_NAME:-nothing}";
        assert_eq!(ask(look, &json!({})).unwrap(), "nothing\n");
        let named = json!({"environment": ["CARGO_PKG_NAME"]});
        assert_eq!(ask(look, &named).unwrap(), "business-process-core\n");
    }

    #[test]
    fn a_program_that_fails_or_never_ends_gives_no_answer() {
        let fails =
            |script: &str, seconds: u64| ask(script, &json!({"seconds": seconds})).unwrap_err();
        assert!(fails("echo '{}'; exit 3", 9).contains("failed"));
        assert!(fails("yes", 60).contains("too long"));
        assert!(fails("printf '\\377'", 9).contains("no text"));
        let began = Instant::now();
        // The second program holds the output open after the first has ended
        assert!(fails("sleep 50 & exit 0", 1).contains("too late"));
        assert!(fails("sleep 50", 1).contains("too late"));
        assert!(began.elapsed() < Duration::from_secs(20));
        let about = json!({});
        let mut none = Asked::new(&json!({"command": ["/nowhere"]})).unwrap();
        assert!(
            none.propose(&Request { about })
                .unwrap_err()
                .contains("did not start")
        );
    }

    #[test]
    fn what_it_started_ends_with_it() {
        let file = std::env::temp_dir().join(format!("ended-{}", std::process::id()));
        let script = format!(
            "(sleep 3; touch '{}') >/dev/null & echo '{{}}'",
            file.display()
        );
        assert_eq!(ask(&script, &json!({})).unwrap(), "{}\n");
        std::thread::sleep(Duration::from_secs(4));
        assert!(!file.exists());
    }

    #[test]
    fn a_wrong_form_is_refused() {
        for from in [
            json!({}),
            json!({"command": []}),
            json!({"command": "sh"}),
            json!({"command": ["sh", 1]}),
            json!({"command": ["sh"], "environment": "HOME"}),
            json!({"command": ["sh"], "seconds": 0}),
            json!({"command": ["sh"], "seconds": 121}),
        ] {
            assert!(Asked::new(&from).is_err(), "{from}");
        }
    }
}
