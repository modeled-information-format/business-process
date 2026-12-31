//! `business-process import-desktop` as a person runs it, on invented recordings only.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod import_desktop {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use serde_json::{Value, json};

    use crate::temporary::temporary;

    const RECORDS: &str = "examples/supplier-invoice";
    /// What the invented recordings hold and no result may show.
    const PLANTED: [&str; 4] = ["Jane", "jane-doe", "hunter2", "Outlook"];
    const STATED: [(&str, &str); 7] = [
        ("--id", "EV-03"),
        ("--source-ref", "urn:example:desktop-sample-1"),
        ("--informant-role", "Accounts clerk"),
        ("--legal-basis", "Invented for a test"),
        ("--participation-agreed", "yes"),
        ("--sensitivity", "Internal"),
        ("--delete-after", "2099-12-31"),
    ];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fixture(name: &str) -> String {
        let file = root().join("fixtures/desktop-samples").join(name);
        std::fs::read_to_string(file).unwrap()
    }

    /// An empty place for the files of one test.
    fn place(name: &str) -> PathBuf {
        let folder = temporary().join(format!("import-desktop-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        // A bundle of its own. Else the new records would count beside those of the repository
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
        folder
    }

    struct Done {
        code: Option<i32>,
        out: String,
        err: String,
    }

    /// Runs the command from the root of the repository. `other` replaces what is stated.
    fn run(recording: &Path, records: &Path, out: &Path, other: &[(&str, &str)]) -> Done {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.current_dir(root()).arg("import-desktop");
        command.arg(recording).arg("--records").arg(records);
        command.arg("--out").arg(out);
        let options: BTreeMap<&str, &str> = STATED.iter().chain(other).copied().collect();
        for (name, value) in options {
            command.arg(name).arg(value);
        }
        let done = command.output().unwrap();
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        Done {
            code: done.status.code(),
            out: text(done.stdout),
            err: text(done.stderr),
        }
    }

    fn sample(name: &str, out: &Path, other: &[(&str, &str)]) -> Done {
        let file = Path::new("fixtures/desktop-samples").join(name);
        run(&file, Path::new(RECORDS), out, other)
    }

    /// The record with the time of its making replaced by the one in the expected record.
    fn record(file: &Path) -> String {
        let text = std::fs::read_to_string(file).unwrap();
        let made = text.split("created: \"").nth(1).unwrap();
        let made = made.split('"').next().unwrap();
        assert!(made.parse::<jiff::Timestamp>().is_ok(), "{made}");
        // Neither the time nor a new version of the command makes the record a wrong one
        let version = concat!("business-process ", env!("CARGO_PKG_VERSION"));
        text.replace(made, "2026-12-30T12:00:00Z")
            .replace(version, "business-process 0.1.0")
    }

    /// Whether the command stopped with this status and message, and wrote nothing.
    fn assert_stopped(done: &Done, code: i32, expected: &str, out: &Path) {
        assert_eq!(
            (done.code, done.out.as_str()),
            (Some(code), ""),
            "{expected}"
        );
        let shown = &done.err;
        assert!(
            shown.starts_with("Error: ") && shown.contains("\n  Fix: "),
            "{shown}"
        );
        assert!(shown.contains(expected), "{expected}: {shown}");
        assert!(!out.exists(), "{expected}");
    }

    #[test]
    fn a_good_sample_gives_exactly_the_expected_record_and_output() {
        let out = place("good").join("new");
        let done = sample("good.xes", &out, &[]);
        assert_eq!((done.code, done.err.as_str()), (Some(1), ""));
        assert_eq!(done.out, fixture("good.json"));
        assert_eq!(record(&out.join("ev-03.md")), fixture("ev-03.md"));
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 1);
        for planted in PLANTED {
            assert!(!fixture("ev-03.md").contains(planted) && !done.out.contains(planted));
        }
    }

    #[test]
    fn each_planted_fault_is_refused_without_showing_what_it_holds() {
        let expected: BTreeMap<String, String> =
            serde_json::from_str(&fixture("refused.json")).unwrap();
        let files = std::fs::read_dir(root().join("fixtures/desktop-samples/refused")).unwrap();
        let mut files: Vec<String> = files
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert!(files.iter().eq(expected.keys()), "{files:?}");
        let out = place("refused").join("new");
        for (file, expected) in expected {
            let done = sample(&format!("refused/{file}"), &out, &[]);
            assert_stopped(&done, 4, &expected, &out);
            for planted in PLANTED {
                assert!(!done.err.contains(planted), "{file}: {}", done.err);
            }
        }
    }

    #[test]
    fn each_recording_of_a_file_gives_a_record_of_its_own() {
        let out = place("two").join("new");
        let done = sample("two.xes", &out, &[]);
        assert_eq!((done.code, done.err.as_str()), (Some(0), ""));
        let first = record(&out.join("ev-03-1.md"));
        let second = record(&out.join("ev-03-2.md"));
        // The day where the worker was, not the one in UTC
        for part in [
            "captured_on: \"2026-03-03\"",
            "Recording 1, events 1 to 4",
            "EV-03-1",
        ] {
            assert!(first.contains(part), "{first}");
        }
        for part in [
            "captured_on: \"2026-03-05\"",
            "Recording 2, events 1 to 3",
            "EV-03-2",
        ] {
            assert!(second.contains(part), "{second}");
        }
        assert!(first.contains("shows 2 steps") && second.contains("shows 1 step of"));
        assert!(!first.contains("What was left out"));
        let id = |text: &str| text.lines().nth(1).unwrap().to_owned();
        assert_ne!(id(&first), id(&second));
        let shown: Value = serde_json::from_str(&done.out).unwrap();
        assert_eq!(shown["links"].as_array().unwrap().len(), 3);
        // No time of an event is in a record or the output
        for text in [&first, &second, &done.out] {
            for time in ["23:5", "00:02", "00:03", "10:00:", "10:30"] {
                assert!(!text.contains(time), "{time}: {text}");
            }
        }
    }

    #[test]
    fn what_a_person_has_to_state_is_required_and_checked() {
        let out = place("stated").join("new");
        for (name, value, expected) in [
            (
                "--participation-agreed",
                "no",
                "the worker did not agree to take part",
            ),
            ("--source-ref", " ", "--source-ref is empty"),
            ("--informant-role", "", "--informant-role is empty"),
            ("--legal-basis", "", "--legal-basis is empty"),
            ("--sensitivity", "", "--sensitivity is empty"),
            ("--id", "", "--id is empty"),
            ("--id", "ev/03", "--id 'ev/03' cannot be the name of a file"),
            (
                "--id",
                "EV-01",
                "a record has the entity_id 'EV-01' already",
            ),
            (
                "--id",
                "ev-01",
                "a record has the entity_id 'EV-01' already",
            ),
            ("--id", " EV-03", "starts or ends with a blank"),
            ("--id", "LOG", "cannot be the name of a file"),
            ("--id", "index", "cannot be the name of a file"),
            ("--delete-after", "2026-03-02", "--delete-after is over"),
            ("--delete-after", "2026-03-01", "--delete-after is over"),
            ("--process", "PAX", "the process is not clear"),
        ] {
            assert_stopped(
                &sample("good.xes", &out, &[(name, value)]),
                4,
                expected,
                &out,
            );
        }
        // The day is over, whatever else is wrong, and before the recording is opened
        let over = [("--delete-after", "2026-03-02"), ("--id", "EV-01")];
        assert_stopped(&sample("nothing.xes", &out, &over), 4, "is over", &out);
        // Without agreement the recording is not even opened
        let done = sample("nothing.xes", &out, &[("--participation-agreed", "no")]);
        assert_stopped(&done, 4, "did not agree", &out);
        for (name, value) in [
            ("--participation-agreed", "perhaps"),
            ("--delete-after", "soon"),
        ] {
            let done = sample("good.xes", &out, &[(name, value)]);
            assert_eq!(
                (done.code, done.out.as_str()),
                (Some(2), ""),
                "{}",
                done.err
            );
        }
        for (left_out, _) in STATED {
            let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
            command.args(["import-desktop", "x", "--records", "x", "--out", "x"]);
            for (name, value) in STATED.iter().filter(|(name, _)| *name != left_out) {
                command.args([name, value]);
            }
            let done = command.output().unwrap();
            assert_eq!(done.status.code(), Some(2), "{left_out}");
            assert!(String::from_utf8(done.stderr).unwrap().contains(left_out));
        }
        let again = place("not-applicable").join("new");
        let done = sample(
            "good.xes",
            &again,
            &[("--participation-agreed", "not-applicable")],
        );
        assert_eq!(done.code, Some(1), "{}", done.err);
        assert!(
            record(&again.join("ev-03.md")).contains("participation_agreed: \"not-applicable\"")
        );
    }

    #[test]
    fn files_that_are_missing_or_in_the_way_stop_the_command() {
        let folder = place("files");
        let out = folder.join("new");
        assert_stopped(&sample("nothing.xes", &out, &[]), 4, "cannot read", &out);
        std::fs::write(folder.join("latin"), [b'<', 0xe9]).unwrap();
        let done = run(&folder.join("latin"), Path::new(RECORDS), &out, &[]);
        assert_stopped(&done, 4, "the file is not UTF-8 text", &out);
        let nowhere = folder.join("no/new");
        assert_stopped(
            &sample("good.xes", &nowhere, &[]),
            5,
            "cannot make",
            &nowhere,
        );
        std::fs::create_dir(&out).unwrap();
        let done = sample("good.xes", &out, &[]);
        assert_eq!((done.code, done.out.as_str()), (Some(3), ""));
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    }

    /// A process with shared, listed and retired names, and a step that another process describes.
    fn write_repair(folder: &Path) {
        std::fs::create_dir_all(folder.join("records/.mif")).unwrap();
        let config = folder.join("records/.mif/config.yaml");
        std::fs::write(config, "linked_bundles: []\n").unwrap();
        let link = |to: &str| json!({"type": "has-element", "target": format!("urn:mif:{to}")});
        let step = |id: &str, entity: Value, links: Value| {
            let mut whole = json!({"entity_type": "process-activity"});
            whole
                .as_object_mut()
                .unwrap()
                .extend(entity.as_object().unwrap().clone());
            json!({"id": id, "entity": whole, "relationships": links})
        };
        let inside: Vec<Value> = ["f", "c"].map(link).into();
        let elements: Vec<Value> = ["a", "b", "c", "d", "e", "g", "b"].map(link).into();
        for (file, front) in [
            (
                "p",
                json!({"id": "p", "entity": {"entity_type": "process-definition", "entity_id": "P", "name": "Repair"}, "relationships": elements}),
            ),
            (
                "a",
                step(
                    "a",
                    json!({"entity_id": "A", "name": "Weigh *it*", "log_names": ["weigh", "scale"]}),
                    json!([{"type": "supported-by-system", "target": "urn:mif:s"}]),
                ),
            ),
            (
                "b",
                step("b", json!({"entity_id": "B", "name": "Pack"}), json!([])),
            ),
            (
                "c",
                step(
                    "c",
                    json!({"entity_id": "C", "name": "Pack"}),
                    json!([{"type": "decomposed-as", "target": "urn:mif:q"}]),
                ),
            ),
            ("d", step("d", json!({"name": "Send"}), json!([]))),
            (
                "e",
                step(
                    "e",
                    json!({"entity_id": "E", "name": "Send", "status": "retired"}),
                    json!([{"type": "decomposed-as", "target": "urn:mif:r"}]),
                ),
            ),
            (
                "f",
                step("f", json!({"entity_id": "F", "name": "Fold"}), json!([])),
            ),
            // No activity, so its name is no step
            (
                "g",
                json!({"id": "g", "entity": {"entity_type": "process-event", "entity_id": "G", "name": "Weigh *it*"}}),
            ),
            // Inside a retired step, so it does not make the name of the current one unclear
            (
                "h",
                step("h", json!({"entity_id": "H", "name": "Send"}), json!([])),
            ),
            (
                "r",
                json!({"id": "r", "entity": {"entity_type": "process-definition", "entity_id": "R", "name": "Old"}, "relationships": [link("h")]}),
            ),
            (
                "q",
                json!({"id": "q", "entity": {"entity_type": "process-definition", "entity_id": "Q", "name": "Pack it"}, "relationships": inside}),
            ),
            (
                "s",
                json!({"id": "s", "entity": {"entity_type": "system", "entity_id": "S", "name": "Scales"}}),
            ),
        ] {
            let text = format!("---\n{front}\n---\n");
            std::fs::write(folder.join(format!("records/{file}.md")), text).unwrap();
        }
    }

    #[test]
    fn names_are_those_of_the_records_and_not_those_of_the_recording() {
        let folder = place("names");
        write_repair(&folder);
        let event = |(name, application): (&str, &str)| {
            let application = if application.is_empty() {
                String::new()
            } else {
                format!("<string key=\"application\" value=\"{application}\"/>")
            };
            format!(
                "<event><string key=\"concept:name\" value=\"{name}\"/><date key=\"time:timestamp\" value=\"2026-03-02T09:00:00Z\"/>{application}</event>"
            )
        };
        let events = [
            ("Recording started", "Jane"),
            ("scale", "Scales"),
            ("Weigh *it*", ""),
            ("Pack", "scales"),
            ("Send", ""),
            ("Fold", ""),
            ("Recording ended", ""),
        ];
        let events: String = events.map(event).concat();
        // With a mark of the byte order, as some programs write it
        let log = format!("\u{feff}<log><trace>{events}</trace></log>");
        std::fs::write(folder.join("sample.xes"), log).unwrap();
        let out = folder.join("new");
        let done = run(
            &folder.join("sample.xes"),
            &folder.join("records"),
            &out,
            &[("--process", "P")],
        );
        assert_eq!((done.code, done.err.as_str()), (Some(1), ""));
        let shown: Value = serde_json::from_str(&done.out).unwrap();
        let one = &shown["recordings"][0];
        assert_eq!(one["activities"][0], json!({"event": 2, "activity": "A"}));
        assert_eq!(
            one["activities"][1],
            json!({"event": 5, "activity": "urn:mif:d"})
        );
        // It belongs to the process that describes a step of this one
        assert_eq!(one["activities"][2], json!({"event": 6, "activity": "F"}));
        assert_eq!(one["unknown_steps"], json!([3]));
        assert_eq!(one["unknown_applications"], json!([4]));
        assert_eq!(one["shared_names"], json!([4]));
        // A name of two activities does not say which of them the recording shows
        assert_eq!(shown["links"].as_array().unwrap().len(), 3);
        let text = record(&out.join("ev-03.md"));
        let list =
            "1. Weigh \\*it\\* (A), in Scales\n2. Pack (B) or Pack (C)\n3. Send\n4. Fold (F)\n";
        assert!(text.contains(list), "{text}");
        assert!(
            !text.contains("scale\n") && !text.contains("Jane"),
            "{text}"
        );
        assert!(!text.contains("ontology:"), "{text}");
    }
}
