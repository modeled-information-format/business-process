//! `business-process generate` on the invented examples.

#[cfg(test)]
mod example;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod generate {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Map, Value, json};

    use crate::example::{changed, copy, ontologies};
    use crate::temporary::temporary;

    const FILES: [&str; 3] = ["instructions.md", "workflow.json", "tests.json"];

    fn folder(name: &str) -> PathBuf {
        let folder = temporary().join(format!("generate-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn tidepool() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidepool-release")
    }

    /// The Tidepool records with other fields in one of them.
    fn tidepool_with(folder: &Path, file: &str, fields: &Map<String, Value>) {
        std::fs::create_dir_all(folder).unwrap();
        for one in std::fs::read_dir(tidepool().join("records")).unwrap() {
            let path = one.unwrap().path();
            std::fs::copy(&path, folder.join(path.file_name().unwrap())).unwrap();
        }
        let path = folder.join(format!("{file}.md"));
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(path, changed(&text, fields)).unwrap();
    }

    fn fields(value: &Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn generate(records: &Path, option: &str, place: &Path) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        let command = command.arg("generate").arg(records);
        let command = command.arg("--ontologies").arg(ontologies());
        let command = command.args(["--automation", "AUTO-1", option]);
        command.arg(place).output().unwrap()
    }

    fn told(done: &Output) -> String {
        let text = [done.stdout.as_slice(), done.stderr.as_slice()].concat();
        String::from_utf8(text).unwrap()
    }

    fn read(folder: &Path) -> Vec<String> {
        let read = |name| std::fs::read_to_string(folder.join(name)).unwrap();
        FILES.into_iter().map(read).collect()
    }

    /// Runs each generated control through `check-action`, and gives the reasons that came up.
    fn run_controls(place: &Path, records: &Path, made: &Path) -> Vec<String> {
        let tests = std::fs::read_to_string(made.join("tests.json")).unwrap();
        let tests: Value = serde_json::from_str(&tests).unwrap();
        assert_eq!(tests["not_tested"], json!([]));
        let mut reasons = Vec::new();
        for case in tests["controls"].as_array().unwrap() {
            let log: Vec<String> = case["log"]
                .as_array()
                .unwrap()
                .iter()
                .map(Value::to_string)
                .collect();
            std::fs::write(place.join("log.jsonl"), log.join("\n")).unwrap();
            std::fs::write(place.join("action.json"), case["action"].to_string()).unwrap();
            let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
            let command = command.arg("check-action").arg(records);
            let command = command.arg("--ontologies").arg(ontologies());
            let command = command.args(["--automation", "AUTO-1", "--log"]);
            let command = command.arg(place.join("log.jsonl")).arg("--action");
            let done = command.arg(place.join("action.json")).output().unwrap();
            let found: Value = serde_json::from_slice(&done.stdout).unwrap();
            assert_eq!(found["why"], case["why"], "{}: {found:#}", case["case"]);
            assert_eq!(found["allowed"], case["allowed"], "{}", case["case"]);
            reasons.push(case["why"].as_str().unwrap_or("allowed").to_owned());
        }
        reasons.sort();
        reasons.dedup();
        reasons
    }

    #[test]
    fn the_same_records_give_the_same_bytes() {
        let place = folder("bytes");
        // The same records, written under other names, so that they are read in another order
        let other = place.join("records");
        std::fs::create_dir_all(&other).unwrap();
        let files = std::fs::read_dir(tidepool().join("records")).unwrap();
        let mut files: Vec<PathBuf> = files.map(|file| file.unwrap().path()).collect();
        files.sort();
        for (number, file) in files.iter().rev().enumerate() {
            std::fs::copy(file, other.join(format!("{number:03}.md"))).unwrap();
        }
        for (records, out) in [
            (tidepool().join("records"), "one"),
            (tidepool().join("records"), "two"),
            (other, "three"),
        ] {
            let done = generate(&records, "--out", &place.join(out));
            assert_eq!(done.status.code(), Some(0), "{}", told(&done));
            // Read by a person once, and kept since
            assert_eq!(
                read(&place.join(out)),
                read(&tidepool().join("expected/automation")),
                "{out}"
            );
        }
    }

    #[test]
    fn a_changed_record_makes_the_files_out_of_date() {
        let kept = tidepool().join("expected/automation");
        let done = generate(&tidepool().join("records"), "--check", &kept);
        assert_eq!(done.status.code(), Some(0), "{}", told(&done));
        let place = folder("changed");
        for (file, change) in [
            ("rel-a2", json!({"description": "Other words"})),
            (
                "rel-a9",
                json!({"description": "Another step of the same process"}),
            ),
            ("rule-1", json!({"statements": ["Another rule."]})),
            ("asm-1", json!({"reason": "Another reason"})),
            ("rel", json!({"definition_version": "2"})),
            ("auto-1", json!({"status": "draft"})),
        ] {
            let records = place.join(file);
            tidepool_with(&records, file, &fields(&change));
            let done = generate(&records, "--check", &kept);
            assert_eq!(done.status.code(), Some(1), "{file}: {}", told(&done));
            assert!(told(&done).starts_with("out of date: "), "{}", told(&done));
        }
        // Files that somebody edited or lost are no longer those of the records either
        let made = place.join("made");
        generate(&tidepool().join("records"), "--out", &made);
        std::fs::write(made.join("workflow.json"), "{}").unwrap();
        std::fs::remove_file(made.join("tests.json")).unwrap();
        let done = generate(&tidepool().join("records"), "--check", &made);
        assert_eq!(told(&done), "out of date: workflow.json, tests.json\n");
    }

    #[test]
    fn each_generated_control_gives_the_answer_that_it_names() {
        let place = folder("controls");
        let reasons = run_controls(
            &place,
            &tidepool().join("records"),
            &tidepool().join("expected/automation"),
        );
        let common = [
            "allowed",
            "forbidden",
            "missing-input",
            "not-allowed-value",
            "not-permitted",
            "out-of-order",
            "stopped",
        ];
        assert_eq!(reasons, common);

        let records = place.join("records");
        let limit = json!({"input": "Invoice amount", "operator": "greater", "value": 500});
        let approvals = [
            json!({"needed": "before-each-commit", "approver_role": "Accounts clerk"}),
            json!({"needed": "above-threshold", "approver_role": "Accounts clerk", "threshold_test": limit}),
        ];
        for (number, approval) in approvals.iter().enumerate() {
            let sheet = json!({"status": "approved", "approval": approval, "stop_rules": [
                {"label": "Three failed in an hour", "count_of": "failed", "at_least": 3, "within_minutes": 60, "then": "stop"},
                {"label": "A very large invoice", "test": {"input": "Invoice amount", "operator": "greater", "value": 9000}, "then": "hand-over"}]});
            copy(&records, &[("auto-1", &fields(&sheet))]);
            let made = place.join(format!("made-{number}"));
            let done = generate(&records, "--out", &made);
            assert_eq!(done.status.code(), Some(0), "{}", told(&done));
            let reasons = run_controls(&place, &records, &made);
            let all = [
                "allowed",
                "approval-needed",
                "case-ended",
                "duplicate",
                "forbidden",
                "missing-input",
                "not-allowed-value",
                "not-permitted",
                "out-of-order",
                "stop-rule",
                "stopped",
            ];
            assert_eq!(reasons, all);
        }
    }

    #[test]
    fn records_that_are_not_ready_give_nothing() {
        let place = folder("refused");
        let records = place.join("records");
        let approved = json!({"status": "approved"});
        for (file, change, expected) in [
            (
                "auto-1",
                json!({"status": "draft"}),
                "its status is draft, not approved",
            ),
            (
                "auto-1",
                json!({"status": "approved", "workflow_steps": null}),
                "wrong-value at entity.workflow_steps",
            ),
            (
                "auto-1",
                json!({"status": "approved", "source_definition_version": "0"}),
                "was made from PAY version 0",
            ),
            (
                "auto-1",
                json!({"status": "approved", "stop_rules": [{"label": "Too often", "count_of": "falied", "at_least": 3, "then": "stop"}]}),
                "wrong-value at entity.stop_rules",
            ),
            (
                "pay-a1",
                json!({"status": "draft"}),
                "PAY-A1 is draft, not confirmed",
            ),
            (
                "asm-1",
                json!({"recommendation": "simplify-first"}),
                "its assessment ASM-1 says simplify-first",
            ),
        ] {
            copy(
                &records,
                &[("auto-1", &fields(&approved)), (file, &fields(&change))],
            );
            let done = generate(&records, "--out", &place.join("made"));
            assert_eq!(done.status.code(), Some(4), "{expected}: {}", told(&done));
            assert!(
                told(&done).contains(expected),
                "{expected}: {}",
                told(&done)
            );
            assert!(!place.join("made").exists());
        }
    }

    #[test]
    fn nothing_is_written_over_files_that_are_there() {
        let place = folder("there");
        let done = generate(&tidepool().join("records"), "--out", &place);
        assert_eq!(done.status.code(), Some(3), "{}", told(&done));
        assert_eq!(std::fs::read_dir(&place).unwrap().count(), 0);
    }

    #[test]
    fn the_names_of_operations_are_written_as_a_program_needs_them() {
        let place = folder("names");
        let records = place.join("records");
        let rule = |operation: &str, rule: &str| json!({"action": rule, "tool": "mail_box", "operation": operation, "rule": rule, "effect": "read"});
        let sheet = json!({"status": "approved", "permitted_actions": ["permit"], "forbidden_actions": ["forbid"],
            "tool_rules": [rule("read_invoice", "permit"), rule("a `b`", "forbid")],
            "workflow_steps": [{"tool": "mail_box", "operation": "read_invoice", "inputs": ["Invoice number"]}]});
        copy(&records, &[("auto-1", &fields(&sheet))]);
        let done = generate(&records, "--out", &place.join("made"));
        assert_eq!(done.status.code(), Some(0), "{}", told(&done));
        let text = &read(&place.join("made"))[0];
        assert!(
            text.contains("- permit: `read_invoice` in `mail_box`\n"),
            "{text}"
        );
        assert!(
            text.contains("- `read_invoice` in `mail_box`; needs"),
            "{text}"
        );
        assert!(
            text.contains("- forbid: `` a `b` `` in `mail_box`\n"),
            "{text}"
        );
    }

    #[test]
    fn work_that_nothing_leads_to_gives_nothing() {
        let place = folder("no-start");
        let records = place.join("records");
        let free = json!({"flow_style": "constrained"});
        copy(
            &records,
            &[
                ("auto-1", &fields(&json!({"status": "approved"}))),
                ("pay", &fields(&free)),
            ],
        );
        for file in std::fs::read_dir(&records).unwrap() {
            let path = file.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let link =
                "- type: followed-by\n  target: urn:mif:6b69b176-60ad-543c-998d-959389751014\n";
            std::fs::write(&path, text.replace(link, "")).unwrap();
        }
        let done = generate(&records, "--out", &place.join("made"));
        assert_eq!(done.status.code(), Some(4), "{}", told(&done));
        assert!(
            told(&done).contains("nothing in the process leads to its work"),
            "{}",
            told(&done)
        );
    }

    #[test]
    fn rules_that_get_in_the_way_of_each_other_are_named_and_not_tested_wrongly() {
        let place = folder("overlap");
        let records = place.join("records");
        let rule = |at_least: u64, then: &str| json!({"label": format!("{at_least} failed"), "count_of": "failed", "at_least": at_least, "then": then});
        let sheet =
            json!({"status": "approved", "stop_rules": [rule(3, "hand-over"), rule(10, "stop")]});
        copy(&records, &[("auto-1", &fields(&sheet))]);
        let made = place.join("made");
        let done = generate(&records, "--out", &made);
        assert_eq!(done.status.code(), Some(0), "{}", told(&done));
        let tests: Value = serde_json::from_str(&read(&made)[2]).unwrap();
        let expected = json!(["Stop rule does not hold: 10 failed: other rules give stop-rule"]);
        assert_eq!(tests["not_tested"], expected);
    }
}
