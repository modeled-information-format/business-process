//! `business-process compare` on the cases in `fixtures/comparison`, whose answers were written by
//! hand from the documentation.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod compare {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use serde_json::{Map, Value, json};

    use crate::temporary::temporary;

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
        let folder = temporary().join(format!("compare-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        // A bundle of its own. Else the records of all tests would count as one set
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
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
        let mut expected = json!({
            "disagreements": case["disagreements"],
            "not_sure": case["not_sure"],
            "already_recorded": case["already_recorded"],
        });
        let records = records(whole, case);
        let mut answer = |is_turned: bool| {
            let place = |place| if is_turned { 999 - place } else { place };
            let folder = write(&format!("{name}-{is_turned}"), &records, |at| {
                format!("{:03}-", place(at))
            });
            let (status, out, err) = run(&folder, &options(case));
            let found: Value = serde_json::from_str(&out).unwrap_or_default();
            // A case that does not say what was passed over leaves that open
            let left = case
                .get("not_compared")
                .unwrap_or_else(|| &found["not_compared"]);
            expected["not_compared"] = left.clone();
            let is_right = !left.is_null()
                && found == expected
                && status.map(i64::from) == case["status"].as_i64();
            (!is_right).then(|| format!("{name}: status {status:?}\n{out}{err}"))
        };
        [false, true].into_iter().filter_map(&mut answer).collect()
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

    const RECORD: &str = include_str!("../../../fixtures/comparison/record.md");

    /// The folder with the records of the case with this name.
    fn folder(name: &str, test: &str) -> PathBuf {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        let mut cases = whole["cases"].as_array().unwrap().iter();
        let case = cases.find(|case| case["name"] == name).unwrap();
        write(test, &records(&whole, case), |_| String::new())
    }

    /// A record without the time at which it was made and the version of the command.
    fn without_time(record: &str) -> String {
        let made = record.split("created: \"").nth(1).unwrap();
        let made = made.split('"').next().unwrap();
        let agent = concat!("business-process ", env!("CARGO_PKG_VERSION"));
        record.replace(made, "TIME").replace(agent, "AGENT")
    }

    #[test]
    fn a_new_disagreement_is_written_as_a_record_that_is_always_the_same() {
        let folder = folder("one-question", "out");
        let out = folder.join("new");
        let to = out.to_str().unwrap();
        let (status, first, err) = run(&folder, &["--process", "P", "--out", to]);
        assert_eq!(status, Some(1), "{err}");
        let files: Vec<PathBuf> = (std::fs::read_dir(&out).unwrap())
            .map(|file| file.unwrap().path())
            .collect();
        assert_eq!(files.len(), 1, "{files:?}");
        let file = files.first().unwrap();
        let text = without_time(&std::fs::read_to_string(file).unwrap());
        assert_eq!(text, RECORD);
        // The folder is there now, and the record holds the difference
        let (status, _, err) = run(&folder, &["--process", "P", "--out", to]);
        assert_eq!(status, Some(3), "{err}");
        let (status, second, err) = run(&folder, &["--process", "P"]);
        assert_eq!(status, Some(0), "{second}{err}");
        let found = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        assert_eq!(found(&second)["disagreements"], json!([]));
        let id = found(&second)["already_recorded"][0]["record"].clone();
        let name = format!("{}.md", id.as_str().unwrap().to_lowercase());
        assert_eq!(file.file_name().unwrap().to_str(), Some(name.as_str()));
        assert!(text.contains(&format!("entity_id: {id}\n")), "{text}");
        assert_eq!(found(&first)["already_recorded"], json!([]));
    }

    #[test]
    fn the_last_line_says_how_much_was_not_compared_also_if_all_agree() {
        let folder = folder("agree", "summary");
        let (status, _, err) = run(&folder, &["--process", "P"]);
        assert_eq!(status, Some(0));
        let expected = "0 new disagreements, 0 not sure, 0 already recorded, 5 not compared. `not_compared` in the result says what and why\n";
        assert_eq!(err, expected);
    }

    #[test]
    fn a_made_record_holds_only_its_own_question() {
        let folder = folder("two-conditions", "own-question");
        let out = folder.join("new");
        let (_, _, err) = run(&folder, &["--process", "P", "--out", out.to_str().unwrap()]);
        let files = || std::fs::read_dir(&out).unwrap().map(|one| one.unwrap());
        assert_eq!(files().count(), 2, "{err}");
        // Whichever definition is the first one
        for first in ["P", "Q"] {
            let (status, answer, err) = run(&folder, &["--process", first]);
            assert_eq!(status, Some(0), "{answer}{err}");
        }
        // Its own record counts before an open one that a person made
        for file in files() {
            let text = std::fs::read_to_string(file.path()).unwrap();
            let text = text.replace("state: \"open\"", "state: \"resolved\"");
            std::fs::write(file.path(), text).unwrap();
        }
        let open = json!({"id": "HAND", "entity": {"entity_type": "source-disagreement", "entity_id": "HAND", "name": "Known", "disagreement_kind": "condition", "resolution_state": "open"}, "relationships": [
            {"type": "disputes", "target": "urn:mif:P-D"}, {"type": "evidenced-by", "target": "urn:mif:EP-D"},
        ]});
        let hand = folder.join("hand.md");
        std::fs::write(&hand, format!("---\n{open}\n---\n")).unwrap();
        let (_, answer, err) = run(&folder, &["--process", "P"]);
        assert!(answer.contains("\"state\": \"resolved\""), "{answer}{err}");
        assert!(!answer.contains("HAND"), "{answer}");
        std::fs::remove_file(hand).unwrap();
        std::fs::remove_file(files().next().unwrap().path()).unwrap();
        let (_, answer, _) = run(&folder, &["--process", "P"]);
        let answer: Value = serde_json::from_str(&answer).unwrap();
        for list in ["disagreements", "already_recorded"] {
            assert_eq!(answer[list].as_array().unwrap().len(), 1, "{answer}");
        }
    }

    #[test]
    fn roles_that_only_an_entity_file_describes_are_compared_by_their_names() {
        let folder = folder("performer", "entities");
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        for (id, name) in [("CLERK", "Clerk"), ("MANAGER", "Manager")] {
            std::fs::remove_file(folder.join(format!("{id}.md"))).unwrap();
            let role = format!("id: {id}\ntype: role\nname: {name}\n");
            std::fs::write(entities.join(format!("{id}.yaml")), role).unwrap();
        }
        for file in std::fs::read_dir(&folder).unwrap() {
            let file = file.unwrap().path();
            if file.is_file() {
                let text = std::fs::read_to_string(&file).unwrap();
                let text = text.replace("urn:mif:CLERK", "urn:mif:entity:role:CLERK");
                let text = text.replace("urn:mif:MANAGER", "urn:mif:entity:role:MANAGER");
                std::fs::write(&file, text).unwrap();
            }
        }
        let (status, answer, err) = run(&folder, &["--process", "P"]);
        assert_eq!(status, Some(1), "{err}");
        for claim in ["Manager does", "Clerk does"] {
            assert!(answer.contains(claim), "{answer}");
        }
    }

    #[test]
    fn a_source_that_shows_a_difference_twice_counts_once() {
        let folder = folder("extra-twice", "counts-once");
        let out = folder.join("new");
        let (status, _, err) = run(&folder, &["--process", "P", "--out", out.to_str().unwrap()]);
        assert_eq!(status, Some(1), "{err}");
        let file = std::fs::read_dir(&out).unwrap().next().unwrap().unwrap();
        let text = std::fs::read_to_string(file.path()).unwrap();
        assert!(text.contains("2 sources of the process"), "{text}");
    }

    #[test]
    fn without_a_new_disagreement_no_folder_is_made() {
        let folder = folder("agree", "no-out");
        let out = folder.join("new");
        let (status, _, err) = run(&folder, &["--process", "P", "--out", out.to_str().unwrap()]);
        assert_eq!(status, Some(0), "{err}");
        assert!(!out.exists());
    }

    #[test]
    fn if_only_the_output_fails_the_new_records_are_there() {
        let folder = folder("missing", "closed-pipe");
        let out = folder.join("new");
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .arg("compare")
            .arg(&folder)
            .args(["--process", "P", "--out"])
            .arg(&out)
            .stdout(writer)
            .output()
            .unwrap();
        assert_eq!(done.status.code(), Some(5), "{done:?}");
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 1);
    }

    #[test]
    fn with_another_first_definition_a_missing_element_is_a_new_extra_one() {
        let folder = folder("missing", "other-first");
        let out = folder.join("new");
        let out = out.to_str().unwrap();
        run(&folder, &["--process", "P", "--out", out]);
        for (first, kind, list) in [
            ("P", "missing-element", "already_recorded"),
            ("Q", "extra-element", "disagreements"),
        ] {
            let (_, answer, err) = run(&folder, &["--process", first]);
            let answer: Value = serde_json::from_str(&answer).unwrap();
            assert_eq!(answer[list][0]["kind"], kind, "{answer}{err}");
        }
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_an_error() {
        let folder = folder("missing", "no-parent");
        let out = folder.join("not/there");
        let (status, _, err) = run(&folder, &["--process", "P", "--out", out.to_str().unwrap()]);
        assert_eq!(status, Some(5), "{err}");
        assert!(err.contains("cannot make"), "{err}");
    }

    #[test]
    fn a_name_that_does_not_fit_is_refused_with_what_to_do() {
        let folder = folder("agree", "refused");
        for (options, reason) in [
            (
                &[][..],
                "the first definition is not clear; the records hold: P, Q",
            ),
            (&["--process", "X"], "the first definition is not clear"),
            (
                &["--process", "P", "--with", "X"],
                "'X' cannot be compared: no definition",
            ),
            (
                &["--process", "P", "--with", "P"],
                "it is the first definition",
            ),
            (
                &["--process", "P", "--same", "P-A", "X"],
                "no record has one of the two",
            ),
            (
                &["--process", "P", "--same", "P-A", "Q-D"],
                "they have different types",
            ),
            (
                &["--process", "P", "--same", "P-A", "P-B"],
                "they do not belong to two of the compared definitions",
            ),
            (
                &[
                    "--process",
                    "P",
                    "--same",
                    "P-A",
                    "Q-A",
                    "--same",
                    "Q-A",
                    "P-B",
                ],
                "one of them is in another pair",
            ),
        ] {
            let (status, out, err) = run(&folder, options);
            assert_eq!(status, Some(4), "{options:?}: {err}");
            assert!(out.is_empty(), "{out}");
            assert!(err.contains(reason), "{options:?}: {err}");
            assert!(err.contains("Fix: name "), "{err}");
        }
        let shared = self::folder("shared-records", "refused-shared");
        let options = ["--process", "P", "--same", "P-A", "P-B"];
        let (status, _, err) = run(&shared, &options);
        assert_eq!(status, Some(4), "{err}");
        assert!(err.contains("belongs to both definitions"), "{err}");
        std::fs::remove_file(folder.join("P.md")).unwrap();
        std::fs::remove_file(folder.join("Q.md")).unwrap();
        let (status, _, err) = run(&folder, &[]);
        assert_eq!(status, Some(4), "{err}");
        assert!(
            err.contains("the records hold: no process definition"),
            "{err}"
        );
    }
}
