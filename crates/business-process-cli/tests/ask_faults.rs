//! What `business-process ask` says when something is wrong with the question or with the records, and how it
//! writes for a person. Each fault is planted in a copy of an example whose answer is known.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod ask_faults {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::sketch;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The supplier invoice example, with `old` replaced by `new` in one of its files.
    fn invoice(name: &str, file: &str, old: &str, new: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ask-faults-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
        for one in std::fs::read_dir(root().join("examples/supplier-invoice")).unwrap() {
            let one = one.unwrap();
            std::fs::copy(one.path(), folder.join(one.file_name())).unwrap();
        }
        let file = folder.join(file);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(old), "the fault cannot be planted");
        std::fs::write(file, text.replacen(old, new, 1)).unwrap();
        folder
    }

    fn run(folder: &Path, ask: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.args(["ask", ask[0]]).arg(folder).args(&ask[1..]);
        command.output().unwrap()
    }

    /// The answer of a command that found something to say beside it.
    fn doubtful(folder: &Path, ask: &[&str]) -> Value {
        let done = run(folder, ask);
        assert_eq!(done.status.code(), Some(1), "{done:?}");
        serde_json::from_slice(&done.stdout).unwrap()
    }

    fn ends(told: &Value) -> Vec<&str> {
        let answer = told["answer"].as_array().unwrap().iter();
        answer.map(|way| way["to"].as_str().unwrap()).collect()
    }

    fn has_problem(told: &Value, words: &str) -> bool {
        let all = told["problems"].as_array().unwrap().iter();
        all.filter_map(Value::as_str).any(|one| one.contains(words))
    }

    #[test]
    fn an_outcome_without_its_condition_is_named_as_open() {
        let condition = "    condition: The supplier or an item does not match, or the amounts differ by more than 2 percent
    test:
      input: Match result
      operator: equal
      value: differs
";
        let folder = invoice("condition", "pay-d1.md", condition, "");
        let open = json!(["the records do not say when PAY-E3 comes after PAY-D1"]);
        let told = doubtful(&folder, &["next", "--element", "PAY-D1"]);
        assert_eq!(told["notes"], open);
        assert_eq!(told["answer"][0]["is_not_stated"], Value::Null);
        assert_eq!(told["answer"][1]["is_not_stated"], true);
        let told = doubtful(&folder, &["paths", "--from", "PAY-A1", "--to", "PAY-E3"]);
        assert_eq!(told["notes"], open);
    }

    #[test]
    fn a_missing_link_and_one_that_leads_nowhere_are_problems_beside_the_answer() {
        let link = "- type: followed-by\n  target: urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6\n";
        let folder = invoice("no-link", "pay-d1.md", link, "");
        let told = doubtful(&folder, &["next", "--element", "PAY-D1"]);
        assert_eq!(ends(&told), ["PAY-A2"]);
        assert!(has_problem(
            &told,
            "outcome target PAY-E3 has no followed-by link"
        ));

        let wrong = link.replace("a89586d3-4814", "a89586d3-4815");
        let folder = invoice("wrong-link", "pay-d1.md", link, &wrong);
        let told = doubtful(&folder, &["next", "--element", "PAY-D1"]);
        assert_eq!(ends(&told), ["PAY-A2"]);
        assert!(has_problem(&told, "is not in the set"));
    }

    #[test]
    fn a_step_that_lost_its_performer_or_its_evidence_is_said_to_have_none() {
        let link = "- type: activity-performed-by\n  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c\n";
        let folder = invoice("performer", "pay-a1.md", link, "");
        let told = doubtful(&folder, &["steps", "--not-by", "ROLE-AC"]);
        assert_eq!(told["answer"][0]["element"], "PAY-A1");
        assert_eq!(told["answer"][0]["is_not_stated"], true);
        let note = "for 1 step the records do not say who does it: PAY-A1";
        assert_eq!(told["notes"], json!([note]));

        let links = "- type: evidenced-by
  target: urn:mif:fbe72eb4-21c3-5c29-81ba-16c05edbc7af
- type: evidenced-by
  target: urn:mif:29caf77b-1bbd-53eb-9729-478d1f25e33d
";
        let folder = invoice("evidence", "pay-a2.md", links, "");
        let told = doubtful(&folder, &["evidence", "--element", "PAY-A2"]);
        assert_eq!(told["answer"][0]["sources"], 0);
        assert_eq!(told["notes"], json!(["no evidence supports PAY-A2"]));
    }

    #[test]
    fn a_question_that_is_not_clear_says_why_and_what_to_do() {
        let folder = invoice(
            "names",
            "role-fm.md",
            "name: Finance manager",
            "name: Accounts clerk",
        );
        for (ask, status, words) in [
            (
                &["steps", "--by", "Accounts clerk"][..],
                4,
                "several records are named 'Accounts clerk': ROLE-AC, ROLE-FM",
            ),
            (
                &["next", "--element", "ROLE-AC"],
                4,
                "'ROLE-AC' is no step, but a role",
            ),
            (
                &["next", "--element", "PAY-A"],
                4,
                "no record is named 'PAY-A'; near to it: PAY-A1, PAY-A2, PAY-A3",
            ),
            (
                &["next", "--element", "PAY-D1", "--outcome", "Maybe"],
                4,
                "no outcome 'Maybe'; its outcomes: Agree, Differ",
            ),
            (
                &["next", "--element", "PAY-A1", "--outcome", "Agree"],
                4,
                "no outcome 'Agree'; its outcomes: none",
            ),
            (
                &["steps", "--process", "ROLE-AC"],
                4,
                "the process is not clear; the records hold: PAY",
            ),
            (
                &["next", "--element", "PAY-A1", "--steps", "0"],
                2,
                "whole number of 1 or more",
            ),
            (
                &[
                    "paths", "--from", "PAY-E1", "--to", "PAY-E3", "--limit", "x",
                ],
                2,
                "whole number of 1 or more",
            ),
            (
                &["steps", "--by", "ROLE-AC", "--not-by", "ROLE-FM"],
                2,
                "cannot be used with",
            ),
        ] {
            let done = run(&folder, ask);
            let said = String::from_utf8(done.stderr).unwrap();
            assert_eq!(done.status.code(), Some(status), "{ask:?}: {said}");
            assert!(said.contains(words), "{ask:?}: {said}");
            assert!(status == 2 || said.contains("\n  Fix: "), "{said}");
            assert!(done.stdout.is_empty(), "{ask:?}");
        }
        let nowhere = run(&folder.join("nowhere"), &["steps"]);
        assert_eq!(nowhere.status.code(), Some(4));
    }

    #[test]
    fn a_record_answers_to_its_id_its_address_and_its_whole_name() {
        let folder = root().join("examples/supplier-invoice");
        let ask = |name: &str| run(&folder, &["next", "--element", name]).stdout;
        let first = ask("PAY-D1");
        assert!(!first.is_empty());
        assert_eq!(ask("urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053"), first);
        assert_eq!(ask("Do the invoice and the purchase order agree?"), first);
    }

    #[test]
    fn more_paths_than_asked_for_are_noted() {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ask-faults-limit");
        sketch::write(&folder, complaint()["records"].as_object().unwrap(), false);
        let told = doubtful(
            &folder,
            &["paths", "--from", "C-D1", "--to", "C-E2", "--limit", "1"],
        );
        assert_eq!(told["answer"].as_array().unwrap().len(), 1);
        let note = "there are more than 1 paths; these are the shortest";
        assert_eq!(told["notes"], json!([note]));
    }

    #[test]
    fn a_process_inside_itself_does_not_run_for_ever() {
        let mut whole = complaint();
        let step = &mut whole["records"]["F-A1"];
        step["activity_type"] = json!("subprocess");
        step["decomposed-as"] = json!(["REF"]);
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ask-faults-circle");
        sketch::write(&folder, whole["records"].as_object().unwrap(), false);
        let told = doubtful(&folder, &["steps", "--process", "CMP"]);
        let steps = told["answer"].as_array().unwrap().iter();
        assert_eq!(steps.filter(|step| step["element"] == "F-A2").count(), 1);
        doubtful(&folder, &["nested", "--process", "CMP"]);
        doubtful(&folder, &["next", "--element", "F-A1", "--steps", "50"]);
        doubtful(&folder, &["paths", "--from", "C-E1", "--to", "C-E2"]);
    }

    /// Records of which each has only its type and its links.
    fn sketched(test: &str, records: &Value) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ask-faults-{test}"));
        sketch::write(&folder, records.as_object().unwrap(), false);
        folder
    }

    fn step(links: &Value) -> Value {
        let mut step = json!({"type": "process-activity"});
        for (name, value) in links.as_object().unwrap() {
            step[name] = value.clone();
        }
        step
    }

    fn paths(told: &Value) -> Vec<String> {
        let all = told["answer"].as_array().unwrap().iter();
        let one = |path: &Value| {
            let steps = path["steps"].as_array().unwrap().iter();
            let steps: Vec<&str> = steps.map(|step| step.as_str().unwrap()).collect();
            steps.join(" ")
        };
        all.map(one).collect()
    }

    fn named(told: &Value) -> Vec<&str> {
        let all = told["answer"].as_array().unwrap().iter();
        all.map(|one| one["element"].as_str().unwrap()).collect()
    }

    #[test]
    fn a_subprocess_at_the_end_of_a_subprocess_is_not_skipped() {
        let folder = sketched(
            "last",
            &json!({
                "P0": {"type": "process-definition", "has-element": ["A0", "A1"]},
                "P1": {"type": "process-definition", "has-element": ["A2", "A3"]},
                "P2": {"type": "process-definition", "has-element": ["A4"]},
                "A0": step(&json!({"decomposed-as": ["P1"], "followed-by": ["A1"]})),
                "A1": step(&json!({})),
                "A2": step(&json!({"followed-by": ["A3"]})),
                "A3": step(&json!({"decomposed-as": ["P2"]})),
                "A4": step(&json!({})),
            }),
        );
        let told = doubtful(&folder, &["paths", "--from", "A0", "--to", "A1"]);
        assert_eq!(paths(&told), ["A0 A2 A3 A4 A1"]);
        let told = doubtful(&folder, &["next", "--element", "A3"]);
        assert_eq!(ends(&told), ["A4", "A1"]);
        assert_eq!(told["answer"][1]["after"], json!(["P2"]));
    }

    #[test]
    fn a_path_that_starts_inside_a_subprocess_passes_no_step_twice() {
        let folder = sketched(
            "inside",
            &json!({
                "P0": {"type": "process-definition", "has-element": ["B", "D"]},
                "P1": {"type": "process-definition", "has-element": ["S1", "S2", "S3", "S4"]},
                "B": step(&json!({"decomposed-as": ["P1"], "followed-by": ["D"]})),
                "D": step(&json!({"followed-by": ["B"]})),
                "S1": step(&json!({"followed-by": ["S2"]})),
                "S2": step(&json!({"followed-by": ["S3", "S4"]})),
                "S3": step(&json!({})),
                "S4": step(&json!({})),
            }),
        );
        let told = doubtful(&folder, &["paths", "--from", "S2", "--to", "S3"]);
        assert_eq!(paths(&told), ["S2 S3"]);
    }

    #[test]
    fn a_path_can_pass_a_shared_subprocess_once_for_each_activity() {
        let folder = sketched(
            "shared",
            &json!({
                "P0": {"type": "process-definition", "has-element": ["X", "Y", "Z"]},
                "P1": {"type": "process-definition", "has-element": ["S1", "S2"]},
                "X": step(&json!({"decomposed-as": ["P1"], "followed-by": ["Y"]})),
                "Y": step(&json!({"decomposed-as": ["P1"], "followed-by": ["Z"]})),
                "Z": step(&json!({})),
                "S1": step(&json!({"followed-by": ["S2"]})),
                "S2": step(&json!({})),
            }),
        );
        let told = doubtful(&folder, &["paths", "--from", "S1", "--to", "Z"]);
        assert_eq!(paths(&told), ["S1 S2 Z", "S1 S2 Y S1 S2 Z"]);
        // It is the same for both activities, so it is told once
        let told = doubtful(&folder, &["paths", "--from", "S1", "--to", "S2"]);
        assert_eq!(paths(&told), ["S1 S2"]);
    }

    #[test]
    fn an_entity_that_nothing_uses_makes_no_question_unclear() {
        let folder = invoice(
            "unused",
            "role-ac.md",
            "name: Accounts clerk",
            "name: Accounts clerk",
        );
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        for (file, id, kind) in [
            ("clerk", "clerk", "role"),
            ("billing", "billing", "process-definition"),
            ("one", "auditor", "role"),
            ("two", "auditor", "role"),
        ] {
            let text = format!("id: {id}\ntype: {kind}\nname: Accounts clerk\n");
            std::fs::write(entities.join(format!("{file}.yaml")), text).unwrap();
        }
        let told: Value =
            serde_json::from_slice(&run(&folder, &["steps", "--by", "Accounts clerk"]).stdout)
                .unwrap();
        assert_eq!(named(&told), ["PAY-A1", "PAY-D1"]);
        let claimed = run(
            &folder,
            &["affects", "--element", "urn:mif:entity:role:auditor"],
        );
        assert_eq!(claimed.status.code(), Some(4), "{claimed:?}");
    }

    #[test]
    fn a_question_about_all_that_follows_ends() {
        let folder = root().join("examples/supplier-invoice");
        let ask = |steps: &str| run(&folder, &["next", "--element", "PAY-A1", "--steps", steps]);
        let all: Value = serde_json::from_slice(&ask("18446744073709551615").stdout).unwrap();
        let some: Value = serde_json::from_slice(&ask("20").stdout).unwrap();
        assert_eq!(all["answer"], some["answer"]);
    }

    #[test]
    fn an_effect_goes_through_information_but_not_back_through_a_decision() {
        let folder = sketched(
            "effect",
            &json!({
                "D": {"type": "decision-point", "outcomes": [{"label": "Yes", "target_id": "A"}], "followed-by": ["A"]},
                "X": {"type": "process-exception", "exception-of": ["D"]},
                "A": step(&json!({"produces-information": ["INFO"]})),
                "INFO": {"type": "information-asset"},
                "B": step(&json!({"consumes-information": ["INFO"]})),
            }),
        );
        let told: Value =
            serde_json::from_slice(&run(&folder, &["affects", "--element", "A"]).stdout).unwrap();
        assert_eq!(named(&told), ["D", "INFO", "B"]);
    }

    #[test]
    fn a_role_that_only_an_attribute_names_is_found() {
        let folder = sketched(
            "role",
            &json!({
                "P": {"type": "process-definition", "has-element": ["A"]},
                "A": step(&json!({"confirmations": [{"role_id": "auditor", "on": "2026-12-30"}]})),
            }),
        );
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        std::fs::write(
            entities.join("auditor.yaml"),
            "id: auditor\ntype: role\nname: Auditor\n",
        )
        .unwrap();
        let told: Value =
            serde_json::from_slice(&run(&folder, &["affects", "--element", "auditor"]).stdout)
                .unwrap();
        assert_eq!(named(&told), ["A", "P"]);
        let told = doubtful(&folder, &["steps", "--by", "auditor"]);
        let note = &told["notes"][0];
        assert!(
            note.as_str().unwrap().starts_with("there is no step that "),
            "{note}"
        );
    }

    fn complaint() -> Value {
        let file = root().join("fixtures/queries/complaint.json");
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    fn pretty(folder: &Path, ask: &[&str]) -> String {
        let mut all = ask.to_vec();
        all.extend(["--format", "pretty"]);
        String::from_utf8(run(folder, &all).stdout).unwrap()
    }

    #[test]
    fn the_text_for_a_person_says_the_same_in_lines() {
        let folder = root().join("examples/supplier-invoice");
        let steps = "\
PAY-A1 \"Match invoice to purchase order\", by ROLE-AC \"Accounts clerk\"
PAY-D1 \"Do the invoice and the purchase order agree?\", by ROLE-AC \"Accounts clerk\"
";
        assert_eq!(pretty(&folder, &["steps", "--by", "ROLE-AC"]), steps);
        let affects = "\
1. DIS-1 \"Is a second approval given?\"
   DIS-1 disputes RULE-1
1. PAY-A2 \"Approve payment\"
   RULE-1 governs-work PAY-A2
2. PAY \"Pay a supplier invoice\"
   PAY has-element PAY-A2
3. AUTO-1 \"Match invoices automatically\"
   AUTO-1 source_definition_id PAY
3. COM-1 \"Pay invoice 4711 by 15 January\"
   COM-1 commitment-under PAY
";
        assert_eq!(
            pretty(&folder, &["affects", "--element", "RULE-1"]),
            affects
        );
        let next = pretty(
            &folder,
            &["next", "--element", "PAY-D1", "--outcome", "Differ"],
        );
        let start = "\
After PAY-D1 \"Do the invoice and the purchase order agree?\":
1. PAY-E3 \"Invoice rejected\", if \"Differ\": The supplier or an item does not match, or the amounts differ by more than 2 percent [Match result equal differs]
Evidence for PAY-D1: EV-01, urn:example:interview-2026-12-10, 00:14:05 to 00:16:40: \"The invoices come by email";
        assert!(next.starts_with(start), "{next}");
        let evidence = pretty(&folder, &["evidence", "--element", "PAY-D1"]);
        assert!(evidence.contains("Separate sources: 2\n"), "{evidence}");
        let path = pretty(&folder, &["paths", "--from", "PAY-E1", "--to", "PAY-A1"]);
        assert!(path.starts_with("Path 1: PAY-E1 \"Invoice received\"\n  -> PAY-A1 "));

        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ask-faults-pretty");
        sketch::write(&folder, complaint()["records"].as_object().unwrap(), false);
        let nested = pretty(&folder, &["nested", "--process", "CMP"]);
        assert!(nested.contains("F-A3"), "{nested}");
        let into = pretty(&folder, &["next", "--element", "C-A2"]);
        assert!(
            into.contains("the first step inside REF \"Refund\""),
            "{into}"
        );
        let back = pretty(&folder, &["next", "--element", "F-E2"]);
        assert!(back.contains("back from inside C-A2"), "{back}");
    }
}
