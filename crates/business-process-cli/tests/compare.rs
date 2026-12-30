//! `business-process compare` on the cases in `fixtures/comparison`, whose answers were written by
//! hand from the documentation.

#[cfg(test)]
mod compare {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use serde_json::{Map, Value, json};

    const CASES: &str = include_str!("../../../fixtures/comparison/cases.json");

    /// A part as text, with the letter of the source in place of `$`.
    fn of_source(part: &Value, source: &str) -> Value {
        serde_json::from_str(&part.to_string().replace('$', source)).unwrap()
    }

    /// Changes one field of a record, or the links of the kinds that a change names.
    fn apply(record: &mut Value, name: &str, value: &Value) {
        if let (Some(links), "links") = (value.as_object(), name) {
            for (link, to) in links {
                record["links"][link] = to.clone();
            }
        } else if value.is_null() {
            record.as_object_mut().unwrap().remove(name);
        } else {
            record[name] = value.clone();
        }
    }

    /// The records of a case by their `entity_id`: both sources and the shared ones, with its changes.
    fn records(whole: &Value, case: &Value) -> Map<String, Value> {
        let mut found = Map::new();
        for part in [
            of_source(&whole["template"], "P"),
            of_source(&whole["template"], "Q"),
            whole["shared"].clone(),
        ] {
            found.extend(part.as_object().unwrap().clone());
        }
        for (id, change) in case["change"].as_object().unwrap() {
            let Some(change) = change.as_object() else {
                assert!(found.remove(id).is_some(), "there is no {id}");
                continue;
            };
            let record = found.entry(id).or_insert_with(|| json!({}));
            for (name, value) in change {
                apply(record, name, value);
            }
        }
        found
    }

    /// Writes the records, each into a file whose name begins with `prefix`, and returns the folder.
    fn write(
        name: &str,
        records: &Map<String, Value>,
        prefix: impl Fn(usize) -> String,
    ) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("compare-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        for (place, (id, record)) in records.iter().enumerate() {
            let mut entity = record.clone();
            let links = entity.as_object_mut().unwrap().remove("links");
            let links: Vec<Value> = (links.as_ref().and_then(Value::as_object).into_iter().flatten())
                .flat_map(|(link, to)| {
                    let to = to.as_array().unwrap().iter();
                    to.map(move |to| json!({"type": link, "target": format!("urn:mif:{}", to.as_str().unwrap())}))
                })
                .collect();
            entity["entity_id"] = json!(id);
            let front = json!({"id": id, "entity": entity, "relationships": links});
            let file = folder.join(format!("{}{id}.md", prefix(place)));
            std::fs::write(file, format!("---\n{front}\n---\n")).unwrap();
        }
        folder
    }

    fn run(folder: &Path, options: &[&str]) -> (Option<i32>, String, String) {
        let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .arg("compare")
            .arg(folder)
            .args(options)
            .output()
            .unwrap();
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        (done.status.code(), text(done.stdout), text(done.stderr))
    }

    /// The options of a case. With one definition named as the first, the others are found.
    fn options(case: &Value) -> Vec<&str> {
        let own = case["options"].as_array().unwrap().iter();
        let own: Vec<&str> = own.map(|one| one.as_str().unwrap()).collect();
        if own.contains(&"--process") {
            own
        } else {
            ["--process", "P"].into_iter().chain(own).collect()
        }
    }

    /// What the command answers to a case that is not as it should be, for each order of the files.
    fn faults(whole: &Value, case: &Value) -> Vec<String> {
        let name = case["name"].as_str().unwrap();
        let expected = json!({
            "disagreements": case["disagreements"],
            "not_sure": case["not_sure"],
            "already_recorded": case["already_recorded"],
        });
        let records = records(whole, case);
        let answer = |is_turned: bool| {
            let place = |place| if is_turned { 999 - place } else { place };
            let folder = write(&format!("{name}-{is_turned}"), &records, |at| {
                format!("{:03}-", place(at))
            });
            let (status, out, err) = run(&folder, &options(case));
            let found: Value = serde_json::from_str(&out).unwrap_or_default();
            let is_right = found == expected && status.map(i64::from) == case["status"].as_i64();
            (!is_right).then(|| format!("{name}: status {status:?}\n{out}{err}"))
        };
        [false, true].into_iter().filter_map(answer).collect()
    }

    #[test]
    fn every_case_gives_its_answer_whatever_the_order_of_the_files() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let cases = whole["cases"].as_array().unwrap();
        let wrong: Vec<String> = cases.iter().flat_map(|case| faults(&whole, case)).collect();
        if let Some(why) = whole["pending"].as_str() {
            assert_eq!(wrong.len(), cases.len() * 2, "take the mark away: {why}");
        } else {
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    }
}
