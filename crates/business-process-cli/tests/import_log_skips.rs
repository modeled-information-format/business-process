//! Which activities a case skipped, as `business-process import-log` counts them, on the cases in
//! `fixtures/event-logs/skips.json`.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod import_log_skips {
    use std::fmt::Write as _;
    use std::process::Command;

    use serde_json::{Value, json};

    use crate::sketch;
    use crate::temporary::temporary;

    const CASES: &str = include_str!("../../../fixtures/event-logs/skips.json");

    const ONTOLOGIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.mif/ontologies");

    /// The events as a XES log, those of no case first.
    fn log(events: &[Value]) -> String {
        let mut cases: Vec<(&Value, String)> = vec![(&Value::Null, String::new())];
        for event in events {
            let place = cases.iter().position(|case| *case.0 == event[2]);
            let place = place.unwrap_or_else(|| {
                cases.push((&event[2], String::new()));
                cases.len() - 1
            });
            let text = &mut cases[place].1;
            write!(
                text,
                r#"<event><string key="concept:name" value={}/>"#,
                event[0]
            )
            .unwrap();
            if event[1].is_string() {
                write!(text, r#"<date key="time:timestamp" value={}/>"#, event[1]).unwrap();
            }
            if event[3].is_string() {
                write!(
                    text,
                    r#"<string key="lifecycle:transition" value={}/>"#,
                    event[3]
                )
                .unwrap();
            }
            text.push_str("</event>");
        }
        let traces = cases.iter().map(|(case, events)| match case {
            Value::Null => events.clone(),
            case => {
                format!(r#"<trace><string key="concept:name" value={case}/>{events}</trace>"#)
            },
        });
        format!("<log>{}</log>", traces.collect::<String>())
    }

    /// Runs one case. `is_turned` turns the order of the files. Gives the rows and the record.
    fn count(case: &Value, is_turned: bool) -> (Value, String) {
        let name = case["name"].as_str().unwrap();
        let folder = temporary().join(format!("skips-{name}-{is_turned}"));
        let mut records = case["records"].as_object().unwrap().clone();
        for record in records.values_mut() {
            let kind = record["type"].as_str().unwrap().to_owned();
            if kind == "definition" {
                record["definition_version"] = json!("1");
            }
            record["type"] = match kind.as_str() {
                "decision-point" => json!(kind),
                kind => json!(format!("process-{kind}")),
            };
        }
        sketch::write(&folder.join("records"), &records, is_turned);
        std::fs::write(folder.join("log"), log(case["log"].as_array().unwrap())).unwrap();
        let run = |arguments: &[&str]| {
            let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
                .current_dir(&folder)
                .args(arguments)
                .output()
                .unwrap();
            assert!(done.stderr.is_empty(), "{name}: {done:?}");
            String::from_utf8(done.stdout).unwrap()
        };
        let arguments =
            "import-log log --records records --process PROC --out records/run.md --id RUN";
        let version = case["version"].as_str();
        let version = version.map(|version| ["--definition-version", version]);
        let arguments: Vec<&str> = (arguments.split(' '))
            .chain(version.into_iter().flatten())
            .collect();
        let found: Value = serde_json::from_str(&run(&arguments)).unwrap();
        // The counts of the record fit together, and fit the process
        let checked = run(&["check", "--ontologies", ONTOLOGIES, "records"]);
        let of_run = checked.lines().filter(|line| line.contains("run.md"));
        // The sketch names no ontology
        let mut of_run = of_run.filter(|line| {
            !line.contains(": ontology nothing") && !line.contains(": namespace nothing")
        });
        assert_eq!(of_run.next(), None, "{name}: {checked}");
        let record = std::fs::read_to_string(folder.join("records/run.md")).unwrap();
        (found["skipped_counts"].clone(), record)
    }

    /// The rows of a case, with the names of their numbers.
    fn expected(rows: &Value) -> Value {
        let names = ["case_count", "without_count", "late_count", "unclear_count"];
        let row = |row: &Value| -> Value {
            let row = names.iter().zip(row.as_array().unwrap());
            row.map(|(name, number)| ((*name).to_owned(), number.clone()))
                .collect()
        };
        let rows = rows.as_object().unwrap().iter();
        rows.map(|(id, numbers)| (id.clone(), row(numbers)))
            .collect()
    }

    #[test]
    fn every_case_gives_its_rows_whatever_the_order_of_the_files() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let cases = whole["cases"].as_array().unwrap().iter();
        let wrong = cases.flat_map(|case| {
            let expected = expected(&case["rows"]);
            let found = [false, true].map(|is_turned| count(case, is_turned).0);
            let wrong = found.into_iter().filter(move |found| *found != expected);
            wrong.map(|found| format!("{}: {found}", case["name"]))
        });
        let wrong: Vec<String> = wrong.collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn the_record_has_the_rows() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let (_, record) = {
            let mut case = whole["cases"][0].clone();
            case["name"] = json!("record");
            count(&case, false)
        };
        let rows = "  skipped_counts:\n    -\n      activity_id: \"In\"\n      case_count: 3\n      without_count: 0\n      late_count: 0\n      unclear_count: 0\n    -\n      activity_id: \"A\"\n      case_count: 3\n      without_count: 1\n      late_count: 0\n      unclear_count: 0\n";
        assert!(record.contains(rows), "{record}");
        let table = "## Skipped activities\n\n| Activity | Cases that went on | Without it | Too late | Not clear |\n|---|---|---|---|---|\n| In | 3 | 0 | 0 | 0 |\n| A | 3 | 1 | 0 | 0 |\n";
        assert!(record.contains(table), "{record}");
    }
}
