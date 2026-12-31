//! `business-process assess` on the cases in `fixtures/automation/assess-cases.json`, whose answers
//! were written by hand.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod assess {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Map, Value, json};

    use crate::sketch;
    use crate::temporary::temporary;

    const CASES: &str = include_str!("../../../fixtures/automation/assess-cases.json");

    fn run(folder: &Path, id: &str, more: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        let command = command.arg("assess").arg(folder).args(["--activity", id]);
        command.args(more).output().unwrap()
    }

    fn answer(folder: &Path, id: &str) -> Value {
        let done = run(folder, id, &[]);
        assert!(done.stderr.is_empty() && done.status.success(), "{done:?}");
        serde_json::from_slice(&done.stdout).unwrap()
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The records with the changes of a case. A null takes a field away.
    fn changed(base: &Value, changes: &Value) -> Map<String, Value> {
        let mut records = base.as_object().unwrap().clone();
        for (id, change) in changes.as_object().unwrap() {
            let record = records.entry(id).or_insert_with(|| json!({}));
            let record = record.as_object_mut().unwrap();
            record.extend(change.as_object().unwrap().clone());
            record.retain(|_, value| !value.is_null());
        }
        records
    }

    #[test]
    fn each_rule_stops_one_case_and_lets_one_through() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        for (number, case) in whole["cases"].as_array().unwrap().iter().enumerate() {
            let records = changed(&whole["base"], &case["set"]);
            let folder = temporary().join(format!("assess-{number}"));
            sketch::write(&folder, &records, number % 2 == 1);
            let found = answer(&folder, case["of"].as_str().unwrap_or("A"));
            let named = |list: &Value| -> Value {
                let rows = list.as_array().unwrap().iter();
                rows.map(|row| row["factor"].clone()).collect()
            };
            let shown = json!([
                found["recommendation"],
                found["recommended_execution"],
                named(&found["reasons"])
            ]);
            let expected = json!([case["recommendation"], case["execution"], case["points"]]);
            assert_eq!(shown, expected, "{}: {found:#}", case["case"]);
        }
    }

    #[test]
    fn the_examples_get_the_answers_that_were_written_by_hand() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        for (folder, answers) in whole["examples"].as_object().unwrap() {
            for (id, expected) in answers.as_object().unwrap() {
                let found = answer(&root().join(folder), id);
                assert_eq!(&found["recommendation"], expected, "{id}: {found:#}");
            }
        }
    }

    #[test]
    fn the_record_passes_the_check_beside_the_others() {
        // Outside the repository: the check finds all of its records, and these are copies
        let name = format!("business-process-assess-record-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        for file in std::fs::read_dir(root().join("examples/supplier-invoice")).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), folder.join(file.file_name())).unwrap();
        }
        let out = folder.join("new.md");
        let done = run(&folder, "PAY-D1", &["--out", out.to_str().unwrap()]);
        assert!(done.status.success(), "{done:?}");
        let mut check = Command::new(env!("CARGO_BIN_EXE_business-process"));
        let check = check.arg("check").arg(&folder).arg("--ontologies");
        let done = check.arg(root().join(".mif/ontologies")).output().unwrap();
        let told = String::from_utf8_lossy(&done.stdout).into_owned();
        assert_eq!(told, "25 documents checked, 0 problems\n");
        // Neither the file nor the identifier is used a second time
        let again = run(&folder, "PAY-D1", &["--out", out.to_str().unwrap()]);
        assert_eq!(again.status.code(), Some(4));
        let other = run(&folder, "PAY-A1", &["--out", out.to_str().unwrap()]);
        assert_eq!(other.status.code(), Some(3));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn what_is_no_activity_is_refused() {
        for id in ["PAY", "NOBODY"] {
            let done = run(&root().join("examples/supplier-invoice"), id, &[]);
            assert_eq!(done.status.code(), Some(4));
            let told = String::from_utf8_lossy(&done.stderr).into_owned();
            assert!(told.contains("no activity or decision"), "{told}");
        }
    }
}
