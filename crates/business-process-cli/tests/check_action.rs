//! `business-process check-action` on the cases in `fixtures/automation/control-cases.json`, whose
//! answers were written by hand.

#[cfg(test)]
mod check_action {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Map, Value, json};

    const CASES: &str = include_str!("../../../fixtures/automation/control-cases.json");

    fn folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("check-action-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The front matter of a record without some fields of its entity, and with these instead, written
    /// as JSON, which YAML can hold.
    fn changed(text: &str, changes: &Map<String, Value>) -> String {
        let (_, front) = text.split_once("---\n").unwrap();
        let (front, _) = front.split_once("\n---\n").unwrap();
        let mut lines: Vec<String> = Vec::new();
        let mut is_dropped = false;
        for line in front.lines() {
            let is_deeper = line.starts_with("   ") || line.starts_with("  -");
            if !is_deeper {
                let name = line.trim().split(':').next().unwrap();
                is_dropped = line.starts_with(' ') && changes.contains_key(name);
            }
            if !is_dropped {
                lines.push(line.to_owned());
            }
            if line == "entity:" {
                let new = changes.iter();
                lines.extend(new.map(|(name, value)| format!("  {name}: {value}")));
            }
        }
        format!("---\n{}\n---\n", lines.join("\n"))
    }

    /// The fields of the control sheet that a case changes.
    fn sheet(whole: &Value, case: &Value) -> Map<String, Value> {
        let mut fields = whole["approved"].as_object().unwrap().clone();
        fields.extend(case["sheet"].as_object().cloned().unwrap_or_default());
        if let Some([tool, operation]) = case["also_forbid"].as_array().map(Vec::as_slice) {
            let rule = |rule: &str| json!({"action": rule, "tool": tool, "operation": operation, "rule": rule, "effect": "commit"});
            let rules = json!([rule("permit"), rule("forbid")]);
            fields.insert("tool_rules".to_owned(), rules);
        }
        fields
    }

    /// The records of the example with the changes of a case.
    fn records(place: &Path, whole: &Value, case: &Value) -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/supplier-invoice");
        let folder = place.join("records");
        std::fs::create_dir_all(&folder).unwrap();
        for file in std::fs::read_dir(&root).unwrap() {
            let file = file.unwrap();
            let changes = match file.file_name().to_str().unwrap() {
                "auto-1.md" => sheet(whole, case),
                "pay.md" => case["definition"].as_object().cloned().unwrap_or_default(),
                _ => Map::new(),
            };
            let text = std::fs::read_to_string(file.path()).unwrap();
            let text = changed(&text, &changes);
            std::fs::write(folder.join(file.file_name()), text).unwrap();
        }
        if let Some(work) = case["automates"].as_str() {
            automate(&root, &folder.join("auto-1.md"), work);
        }
        folder
    }

    /// Lets the control sheet automate another activity.
    fn automate(root: &Path, sheet: &Path, work: &str) {
        let id = |file: &str| {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let line = text.lines().find(|line| line.starts_with("id: ")).unwrap();
            line.replace("id: ", "urn:mif:")
        };
        let text = std::fs::read_to_string(sheet).unwrap();
        let text = text.replace(
            &id("pay-a1.md"),
            &id(&format!("{}.md", work.to_lowercase())),
        );
        std::fs::write(sheet, text).unwrap();
    }

    fn run(place: &Path, records: &Path, log: &str, action: &Value) -> Output {
        std::fs::write(place.join("log.jsonl"), log).unwrap();
        std::fs::write(place.join("action.json"), action.to_string()).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        let command = command.arg("check-action").arg(records);
        let command = command.args(["--automation", "AUTO-1", "--log"]);
        let command = command.arg(place.join("log.jsonl")).arg("--action");
        command.arg(place.join("action.json")).output().unwrap()
    }

    /// The log of a case, one event in each line.
    fn log(whole: &Value, case: &Value, made_from: &Value) -> String {
        let one = |one: &Value| {
            let mut event = one
                .as_str()
                .map_or(one, |name| &whole["events"][name])
                .clone();
            if event["event"] == "started" && event.get("made_from").is_none() {
                event["made_from"] = made_from.clone();
            }
            event
        };
        let mut events: Vec<Value> = case["log"].as_array().unwrap().iter().map(one).collect();
        if let Some([number, at]) = case["failures"].as_array().map(Vec::as_slice) {
            let failed =
                |number| json!({"at": at, "case": format!("F-{number}"), "event": "failed"});
            events.extend((0..number.as_u64().unwrap()).map(failed));
        }
        let lines: Vec<String> = events.iter().map(Value::to_string).collect();
        lines.join("\n")
    }

    #[test]
    fn each_rule_allows_one_action_and_refuses_one() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        for (number, case) in whole["cases"].as_array().unwrap().iter().enumerate() {
            let place = folder(&number.to_string());
            let records = records(&place, &whole, case);
            let mut action = whole["actions"][case["action"].as_str().unwrap()].clone();
            for (name, value) in case["with"].as_object().into_iter().flatten() {
                action[name] = value.clone();
            }
            let first = run(&place, &records, "", &action);
            let first: Value = serde_json::from_slice(&first.stdout).unwrap();
            let done = run(
                &place,
                &records,
                &log(&whole, case, &first["made_from"]),
                &action,
            );
            let name = &case["case"];
            assert!(done.stderr.is_empty(), "{name}: {done:?}");
            let found: Value = serde_json::from_slice(&done.stdout).unwrap();
            assert_eq!(found["why"], case["why"], "{name}: {found:#}");
            assert_eq!(found["allowed"], json!(case["why"].is_null()), "{name}");
            assert_eq!(
                done.status.code(),
                Some(i32::from(!case["why"].is_null())),
                "{name}"
            );
        }
    }

    #[test]
    fn what_cannot_be_read_allows_nothing() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let place = folder("unusable");
        let records = records(&place, &whole, &json!({}));
        let read = &whole["actions"]["read"];
        let with = |name: &str, value: Value| {
            let mut action = read.clone();
            action[name] = value;
            action
        };
        for (log, action, expected) in [
            ("{", read.clone(), "is no JSON"),
            (
                "{\"at\": \"2026-12-30T09:00:00Z\", \"event\": \"alowed\"}",
                read.clone(),
                "alowed is no event",
            ),
            (
                "{\"event\": \"stopped\"}",
                read.clone(),
                "line 1 of the log: has no time",
            ),
            ("", with("at", json!("today")), "the action: has no time"),
            ("", with("tool", json!("")), "has no tool"),
            ("", with("case", json!(null)), "has no case"),
            ("", with("inputs", json!([])), "its inputs are no object"),
        ] {
            let done = run(&place, &records, log, &action);
            assert_eq!(done.status.code(), Some(4), "{expected}");
            assert!(done.stdout.is_empty());
            let told = String::from_utf8_lossy(&done.stderr).into_owned();
            assert!(told.contains(expected), "{told}");
        }
    }
}
