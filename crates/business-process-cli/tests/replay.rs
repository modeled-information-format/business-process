//! `business-process replay` and what `compare` makes of it, on the cases in
//! `fixtures/automation/replay-cases.json`, whose answers were written by hand.

#[cfg(test)]
mod example;

#[cfg(test)]
mod replay {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::example::{copy, ontologies};

    const CASES: &str = include_str!("../../../fixtures/automation/replay-cases.json");

    fn folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("replay-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The example with an approved control sheet and other fields in it.
    fn records(place: &Path, changes: &Value) -> PathBuf {
        let mut sheet = changes.as_object().cloned().unwrap_or_default();
        sheet.entry("status").or_insert(json!("approved"));
        copy(&place.join("records"), &[("auto-1", &sheet)]);
        place.join("records")
    }

    fn run(arguments: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.args(arguments).output().unwrap()
    }

    fn json_of(done: &Output) -> Value {
        assert!(!done.stdout.is_empty(), "{done:?}");
        serde_json::from_slice(&done.stdout).unwrap()
    }

    /// The digest of the records, which the check of any action gives.
    fn made_from(place: &Path, records: &Path) -> Value {
        let (log, action) = (place.join("none.jsonl"), place.join("action.json"));
        std::fs::write(&log, "").unwrap();
        let any =
            json!({"at": "2026-12-30T09:00:00Z", "case": "I-1", "tool": "A", "operation": "B"});
        std::fs::write(&action, any.to_string()).unwrap();
        let done = run(&[
            "check-action",
            records.to_str().unwrap(),
            "--automation",
            "AUTO-1",
            "--ontologies",
            ontologies().to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
            "--action",
            action.to_str().unwrap(),
        ]);
        json_of(&done)["made_from"].clone()
    }

    fn log(place: &Path, records: &Path, whole: &Value, case: &Value) -> PathBuf {
        let made_from = made_from(place, records);
        let event = |name: &Value| {
            let mut event = whole["events"][name.as_str().unwrap()].clone();
            assert!(event.is_object(), "{name}");
            if event["event"] == "started" && event["made_from"].is_null() {
                event["made_from"] = made_from.clone();
            }
            event.to_string()
        };
        let lines: Vec<String> = case["log"].as_array().unwrap().iter().map(event).collect();
        std::fs::write(place.join("log.jsonl"), lines.join("\n")).unwrap();
        place.join("log.jsonl")
    }

    fn replay(records: &Path, log: &Path, more: &[&str]) -> Output {
        let folder = ontologies();
        let mut arguments = vec![
            "replay",
            records.to_str().unwrap(),
            "--automation",
            "AUTO-1",
            "--ontologies",
            folder.to_str().unwrap(),
            "--log",
            log.to_str().unwrap(),
        ];
        arguments.extend(more);
        run(&arguments)
    }

    /// Only the run is behind what the automation did, and a source only behind the step.
    fn claims_are_true(disagreement: &Value) {
        for claim in disagreement["claims"].as_array().unwrap() {
            let is_run = claim["evidence_id"] == "RUN-02";
            let text = claim["claim"].as_str().unwrap();
            assert_eq!(text.contains("AUTO-1"), is_run, "{text}");
        }
    }

    /// Copies the files of a folder to others.
    fn add(from: &Path, to: &Path) {
        for file in std::fs::read_dir(from).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
        }
    }

    #[test]
    fn each_departure_is_found_and_has_a_disagreement_record() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        for (number, case) in whole["cases"].as_array().unwrap().iter().enumerate() {
            let name = case["case"].as_str().unwrap();
            let place = folder(&number.to_string());
            let records = records(&place, &case["sheet"]);
            let log = log(&place, &records, &whole, case);
            // The record goes to the others, so that they are checked and compared together
            let out = records.join("run-02.md");
            let mut more = vec!["--out", out.to_str().unwrap(), "--id", "RUN-02"];
            more.extend(
                case["only"]
                    .as_str()
                    .into_iter()
                    .flat_map(|one| ["--case", one]),
            );
            let done = replay(&records, &log, &more);
            let found = json_of(&done);
            assert_eq!(found["departures"], case["departures"], "{name}: {found:#}");
            for (field, count) in case["counts"].as_object().unwrap() {
                assert_eq!(&found[field], count, "{name}: {field}");
            }
            let departures = case["departures"].as_array().unwrap().len();
            let unknown = &case["counts"]["open_case_count"] != 0
                || &case["counts"]["other_records_count"] != 0;
            assert_eq!(
                done.status.code(),
                Some(i32::from(departures > 0 || unknown)),
                "{name}"
            );

            let folder = ontologies();
            let check = [
                "check",
                records.to_str().unwrap(),
                "--ontologies",
                folder.to_str().unwrap(),
            ];
            let done = run(&check);
            assert_eq!(done.status.code(), Some(0), "{name}: {done:?}");

            let new = place.join("disagreements");
            let done = run(&[
                "compare",
                records.to_str().unwrap(),
                "--out",
                new.to_str().unwrap(),
            ]);
            let compared = json_of(&done);
            let is_ours = |one: &&Value| {
                one["name"]
                    .as_str()
                    .unwrap()
                    .starts_with("Why did this happen in AUTO-1")
            };
            let ours = compared["disagreements"]
                .as_array()
                .unwrap()
                .iter()
                .filter(is_ours);
            assert_eq!(ours.count(), departures, "{name}: {compared:#}");
            for one in compared["disagreements"]
                .as_array()
                .unwrap()
                .iter()
                .filter(is_ours)
            {
                assert_eq!(one["suspected_cause"], "unknown", "{name}");
                claims_are_true(one);
            }
            let not_sure = compared["not_sure"].to_string();
            assert_eq!(
                not_sure.contains("have no end yet"),
                case["counts"]["open_case_count"] != 0
            );
            assert_eq!(
                not_sure.contains("began with other records"),
                case["counts"]["other_records_count"] != 0
            );
            // The new records are right too, and the next comparison knows them
            if new.exists() {
                add(&new, &records);
                let done = run(&check);
                assert_eq!(done.status.code(), Some(0), "{name}: {done:?}");
                let again = json_of(&run(&["compare", records.to_str().unwrap()]));
                assert_eq!(again["disagreements"], json!([]), "{name}");
            }
        }
    }

    #[test]
    fn what_cannot_be_held_against_the_records_is_said() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let place = folder("unusable");
        for (sheet, only, expected) in [
            (
                json!({"status": "draft"}),
                "I-1",
                "is not approved for the version",
            ),
            (json!({}), "I-9", "has no such case"),
            (json!({"workflow_steps": []}), "I-1", "auto-1.md"),
        ] {
            let records = records(&place, &sheet);
            let log = log(&place, &records, &whole, &json!({"log": ["started"]}));
            let done = replay(&records, &log, &["--case", only]);
            assert_eq!(done.status.code(), Some(4), "{expected}: {done:?}");
            let told = String::from_utf8_lossy(&done.stderr).into_owned();
            assert!(told.contains(expected), "{told}");
        }
        let records = records(&place, &json!({}));
        for (line, expected) in [
            (
                r#"{"at": "2026-12-30T09:00:00Z", "event": "done"}"#,
                "has no case",
            ),
            ("", "has no such case"),
        ] {
            std::fs::write(place.join("log.jsonl"), line).unwrap();
            let done = replay(&records, &place.join("log.jsonl"), &[]);
            assert_eq!(done.status.code(), Some(4), "{expected}: {done:?}");
            assert!(
                String::from_utf8_lossy(&done.stderr).contains(expected),
                "{done:?}"
            );
        }
    }

    #[test]
    fn a_running_automation_is_the_one_that_was_approved() {
        let place = folder("running");
        let digest = |changes: Value| made_from(&place, &records(&place, &changes));
        let approved = digest(json!({"status": "approved"}));
        assert_eq!(approved, digest(json!({"status": "running"})));
        assert_ne!(approved, digest(json!({"status": "suspended"})));
        assert_ne!(approved, digest(json!({"limits": ["Another limit"]})));
    }
}
