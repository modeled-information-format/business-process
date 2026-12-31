//! `business-process ask` against answers that were written by hand.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod ask {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::sketch;
    use crate::temporary::temporary;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fixture(name: &str) -> Value {
        let file = root().join("fixtures/queries").join(name);
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    /// Asks the question whose words stand in `ask`: first which one, then its options.
    fn run(folder: &Path, ask: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.args(["ask", ask[0]]).arg(folder).args(&ask[1..]);
        command.output().unwrap()
    }

    fn found(done: &Output) -> Value {
        assert!(done.stderr.is_empty(), "{done:?}");
        serde_json::from_slice(&done.stdout).unwrap()
    }

    fn pretty(value: &Value) -> String {
        format!("{value:#}")
    }

    fn hold_to(folder: &Path, whole: &Value) {
        // Each stands beside every answer, because the records are the same
        let problems = whole["problems"].as_array().map_or(&[][..], Vec::as_slice);
        for one in whole["questions"].as_array().unwrap() {
            let ask: Vec<&str> = (one["ask"].as_array().unwrap().iter())
                .map(|word| word.as_str().unwrap())
                .collect();
            let done = run(folder, &ask);
            let told = found(&done);
            let question = &one["question"];
            let answer = pretty(&told["answer"]);
            assert_eq!(answer, pretty(&one["answer"]), "{question}");
            let notes = one.get("notes").cloned().unwrap_or_else(|| json!([]));
            assert_eq!(told["notes"], notes, "{question}");
            let given = told["problems"].as_array().unwrap();
            assert_eq!(given.len(), problems.len(), "{question}: {given:?}");
            for (given, problem) in given.iter().zip(problems) {
                let is_same = given.as_str().unwrap().ends_with(problem.as_str().unwrap());
                assert!(is_same, "{question}: {given}");
            }
            let is_whole = problems.is_empty() && one["status"].is_null();
            let status = i64::from(!is_whole);
            let given = done.status.code().map(i64::from);
            assert_eq!(given, Some(status), "{question}");
        }
    }

    fn complaint(name: &str, is_turned: bool) -> (PathBuf, Value) {
        let folder = temporary().join(format!("ask-{name}"));
        let whole = fixture("complaint.json");
        sketch::write(&folder, whole["records"].as_object().unwrap(), is_turned);
        (folder, whole)
    }

    #[test]
    fn the_supplier_invoice_gives_the_answers_that_were_written_by_hand() {
        let whole = fixture("supplier-invoice.json");
        hold_to(&root().join("examples/supplier-invoice"), &whole);
    }

    #[test]
    fn the_tidepool_release_gives_the_answers_that_were_written_by_hand() {
        let whole = fixture("tidepool-release.json");
        let folder = root().join("fixtures/tidepool-release/records");
        hold_to(&folder, &whole);
    }

    #[test]
    fn processes_in_processes_and_work_by_others_are_answered_whatever_the_order_of_the_files() {
        for (name, is_turned) in [("straight", false), ("turned", true)] {
            let (folder, whole) = complaint(name, is_turned);
            hold_to(&folder, &whole);
        }
    }
}
