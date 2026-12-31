//! `business-process read-back` against texts that were written by hand, byte for byte.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod read_back {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::sketch;
    use crate::temporary::temporary;

    const ODD: &str = include_str!("../../../fixtures/readback/odd-cases.json");
    const ODD_TEXT: &str = include_str!("../../../fixtures/readback/odd-cases.md");
    const MANY: &str = include_str!("../../../fixtures/readback/many-steps.json");
    const MANY_SHORT: &str = include_str!("../../../fixtures/readback/many-steps.short.md");

    fn run(folder: &Path, more: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.arg("read-back").arg(folder).args(more);
        command.output().unwrap()
    }

    fn assert_text(done: &Output, expected: &str) {
        assert!(done.stderr.is_empty() && done.status.success(), "{done:?}");
        assert_eq!(String::from_utf8_lossy(&done.stdout), expected);
    }

    fn odd(name: &str, is_turned: bool) -> PathBuf {
        sketched(name, ODD, is_turned)
    }

    fn sketched(name: &str, whole: &str, is_turned: bool) -> PathBuf {
        let folder = temporary().join(format!("read-back-{name}"));
        let whole: Value = serde_json::from_str(whole).unwrap();
        sketch::write(&folder, whole["records"].as_object().unwrap(), is_turned);
        folder
    }

    /// The file of the record with this `entity_id`.
    fn file_of(folder: &Path, id: &str) -> PathBuf {
        let end = format!("-{id}.md");
        let mut files = std::fs::read_dir(folder).unwrap().map(|one| one.unwrap());
        let file = files.find(|one| one.file_name().to_str().unwrap().get(2..) == Some(&end));
        file.unwrap().path()
    }

    #[test]
    fn whole_examples_give_the_texts_that_were_written_by_hand() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (records, text) in [
            (
                "fixtures/tidepool-release/records",
                "fixtures/tidepool-release/expected/readback.md",
            ),
            (
                "examples/supplier-invoice",
                "fixtures/readback/supplier-invoice.md",
            ),
        ] {
            let expected = std::fs::read_to_string(root.join(text)).unwrap();
            assert_text(&run(&root.join(records), &[]), &expected);
        }
    }

    #[test]
    fn odd_cases_give_their_text_whatever_the_order_of_the_files() {
        for (name, is_turned) in [("straight", false), ("turned", true)] {
            assert_text(
                &run(&odd(name, is_turned), &["--process", "LEND"]),
                ODD_TEXT,
            );
        }
    }

    #[test]
    fn the_short_form_names_each_step_of_a_small_process() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = root.join("fixtures/readback/supplier-invoice.short.md");
        let expected = std::fs::read_to_string(text).unwrap();
        let folder = root.join("examples/supplier-invoice");
        assert_text(&run(&folder, &["--short"]), &expected);
    }

    #[test]
    fn the_short_form_puts_many_steps_together_and_asks_ten_questions() {
        for (name, is_turned) in [("many", false), ("many-turned", true)] {
            assert_text(
                &run(&sketched(name, MANY, is_turned), &["--short"]),
                MANY_SHORT,
            );
        }
    }

    #[test]
    fn the_short_form_tells_who_is_not_known_and_which_record_is_retired() {
        let expected = include_str!("../../../fixtures/readback/odd-cases.short.md");
        let folder = odd("odd-short", false);
        assert_text(&run(&folder, &["--process", "LEND", "--short"]), expected);
    }

    #[test]
    fn the_short_form_says_how_many_steps_it_cuts_off_and_asks_only_open_questions() {
        let step = |number: usize| {
            json!({"type": "process-activity", "name": format!("Step {number}"), "activity_type": "manual",
            "activity-performed-by": [if number % 4 < 2 { "A" } else { "B" }], "followed-by": [format!("S{:02}", number + 1)]})
        };
        let mut records = serde_json::Map::new();
        let ids: Vec<String> = (0..=34).map(|number| format!("S{number:02}")).collect();
        for (number, id) in ids.iter().enumerate() {
            records.insert(id.clone(), step(number));
        }
        records["S34"] = json!({"type": "process-event", "name": "Done", "event_position": "end"});
        records.insert(
            "P".to_owned(),
            json!({"type": "process-definition", "name": "Long", "has-element": ids}),
        );
        for name in ["A", "B"] {
            records.insert(name.to_owned(), json!({"type": "role", "name": name}));
        }
        let whole = json!({"records": records}).to_string();
        let done = run(&sketched("cut", &whole, false), &["--short"]);
        let text = String::from_utf8(done.stdout).unwrap();
        // 34 steps in 17 lines of two
        assert!(text.ends_with("\n- And 4 more steps.\n"), "{text}");
        assert!(!text.contains("question"), "{text}");
    }

    #[test]
    fn a_fixed_order_asks_for_what_the_links_leave_out() {
        let folder = odd("ordered", false);
        let file = file_of(&folder, "LEND");
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, text.replace("\"mixed\"", "\"ordered\"")).unwrap();
        let more = "- What comes after this: The week is over? (W1)\n- What leads to this end: The tool is lost? (E9)\n";
        let before = "- What do you do when this happens: The power is out? (X1)";
        let expected = ODD_TEXT
            .replace("- The steps do not have one fixed order.\n", "")
            .replace(before, &format!("{more}{before}"));
        assert_text(&run(&folder, &["--process", "LEND"]), &expected);
    }

    #[test]
    fn a_role_from_an_entity_file_and_an_address_as_a_target_are_told() {
        let folder = temporary().join("read-back-entities");
        let records = json!({
            "P": {"type": "process-definition", "name": "Lend", "has-element": ["D", "A"], "confirmations": [{"role_id": "desk", "confirmed_on": "2026-12-28"}]},
            "D": {"type": "decision-point", "name": "Ready?", "gateway_kind": "exclusive", "direction": "split", "outcomes": [{"label": "Yes", "condition": "It is", "target_id": "URN:MIF:a"}], "followed-by": ["A"]},
            "A": {"type": "process-activity", "name": "Hand it out"},
        });
        sketch::write(&folder, records.as_object().unwrap(), false);
        // A record without an entity_id is named by its address
        let file = file_of(&folder, "A");
        let text = std::fs::read_to_string(&file).unwrap();
        let text = text.replace("\"entity_id\":\"A\",", "");
        let link = json!({"type": "activity-performed-by", "target": "urn:mif:entity:role:desk"});
        let text = text.replace(
            "\"relationships\":[]",
            &format!("\"relationships\":[{link}]"),
        );
        std::fs::write(&file, text).unwrap();
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        let role = "type: role\nid: desk\nname: Front desk\n";
        std::fs::write(entities.join("desk.yaml"), role).unwrap();
        let told = run(&folder, &[]);
        let told = String::from_utf8_lossy(&told.stdout).into_owned();
        for expected in [
            "Yes: It is. Then comes step 2.",
            "Front desk does this.",
            "Lend. (P) Front desk on 2026-12-28.",
        ] {
            assert!(told.contains(expected), "{expected}: {told}");
        }
    }

    #[test]
    fn several_processes_are_refused_with_what_to_do() {
        let done = run(&odd("several", false), &[]);
        assert_eq!(done.status.code(), Some(4));
        assert!(done.stdout.is_empty());
        let expected = "Error: the process is not clear; the records hold: LEND, LEND-2\n  Fix: name the entity_id of one definition with --process\n";
        assert_eq!(String::from_utf8_lossy(&done.stderr), expected);
    }
}
