//! `business-process replay` and what `compare` makes of it, on the cases in
//! `fixtures/automation/replay-cases.json`, whose answers were written by hand.

#[cfg(test)]
mod example;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod replay {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::example::{copy, ontologies};
    use crate::temporary::temporary;

    const CASES: &str = include_str!("../../../fixtures/automation/replay-cases.json");

    fn folder(name: &str) -> PathBuf {
        let folder = temporary().join(format!("replay-{name}"));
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
                "its status is draft, not approved",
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
                r#"{"at": "2026-12-30T09:00:00Z", "event": "done", "tool": "A", "operation": "B", "inputs": {}}"#,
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

    #[test]
    fn a_record_of_one_case_has_the_times_of_that_case() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let place = folder("times");
        let records = records(&place, &json!({}));
        let log = log(
            &place,
            &records,
            &whole,
            &json!({"log": ["started", "handed-over", "started-3"]}),
        );
        let later = r#"{"at": "2026-12-31T09:00:00Z", "case": "I-3", "event": "handed-over"}"#;
        let text = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, format!("{text}\n{later}")).unwrap();
        for (more, ended) in [
            (&["--case", "I-1"][..], "2026-12-30T09:09:00Z"),
            (&[], "2026-12-31T09:00:00Z"),
        ] {
            let out = place.join("run.md");
            let _ = std::fs::remove_file(&out);
            let mut arguments = vec!["--id", "RUN-02", "--out", out.to_str().unwrap()];
            arguments.extend(more);
            let done = replay(&records, &log, &arguments);
            assert_eq!(done.status.code(), Some(0), "{done:?}");
            let record = std::fs::read_to_string(&out).unwrap();
            assert!(record.contains(&format!("ended: \"{ended}\"")), "{record}");
        }
    }

    #[test]
    fn two_automations_that_do_the_same_give_two_disagreements() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let place = folder("two");
        let records = records(&place, &json!({}));
        let log = log(
            &place,
            &records,
            &whole,
            &json!({"log": ["started", "pay", "handed-over"]}),
        );
        let out = records.join("run-02.md");
        replay(
            &records,
            &log,
            &["--id", "RUN-02", "--out", out.to_str().unwrap()],
        );
        for (from, to) in [("auto-1.md", "auto-2.md"), ("run-02.md", "run-03.md")] {
            let text = std::fs::read_to_string(records.join(from)).unwrap();
            let start = text.find("id: ").unwrap() + 4;
            let id = text[start..].lines().next().unwrap().to_owned();
            let new = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22";
            let text = text.replacen(&id, &format!("\"{new}\""), 1);
            let text = text.replace("AUTO-1", "AUTO-2").replace("RUN-02", "RUN-03");
            std::fs::write(records.join(to), text).unwrap();
        }
        let found = json_of(&run(&["compare", records.to_str().unwrap()]));
        let names = found["disagreements"].to_string();
        for id in ["AUTO-1", "AUTO-2"] {
            assert!(
                names.contains(&format!("Why did this happen in {id}: Send payment")),
                "{found:#}"
            );
        }
    }
    #[test]
    fn an_older_dispute_about_the_work_does_not_hide_a_departure() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let place = folder("older");
        let approval = json!({"needed": "before-each-commit", "approver_role": "Accounts clerk"});
        let records = records(&place, &json!({"approval": approval}));
        let log = log(
            &place,
            &records,
            &whole,
            &json!({"log": ["started", "read", "ordered", "write", "finished"]}),
        );
        let out = records.join("run-02.md");
        replay(
            &records,
            &log,
            &["--id", "RUN-02", "--out", out.to_str().unwrap()],
        );
        let id = |name: &str| {
            let text = std::fs::read_to_string(records.join(name)).unwrap();
            let id = text.lines().find_map(|line| line.strip_prefix("id: "));
            id.unwrap().trim_matches('"').to_owned()
        };
        // People disagree on who does the same step, on the ground of one of its sources
        let dispute = std::fs::read_to_string(records.join("dis-1.md")).unwrap();
        let dispute = dispute
            .replace(&id("dis-1.md"), "4f1c7f0e-3a52-4c1b-8a8e-5b7d8e2f9c10")
            .replace("DIS-1", "DIS-2")
            .replace("kind: missing-element", "kind: performer")
            .replace("2c221e30-486d-5e33-9f0b-95b6f9d99058", &id("pay-a1.md"));
        let new = |dispute: &str| {
            std::fs::write(records.join("dis-2.md"), dispute).unwrap();
            let found = json_of(&run(&["compare", records.to_str().unwrap()]));
            let new = found["disagreements"].to_string();
            new.contains("Why did this happen in AUTO-1: Write match result")
        };
        assert!(new(&dispute));
        // A person's own record of what this automation did holds it
        assert!(!new(&dispute
            .replace("RUN-01", "RUN-02")
            .replace(&id("run-01.md"), &id("run-02.md"))));
    }
}
