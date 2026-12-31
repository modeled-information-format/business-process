//! The command as a person runs it.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod check {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use crate::temporary::temporary;

    const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

    fn run(folder: &Path) -> (Option<i32>, String, String) {
        run_with_ontologies(folder, &Path::new(ROOT).join(".mif/ontologies"))
    }

    fn run_with_ontologies(folder: &Path, ontologies: &Path) -> (Option<i32>, String, String) {
        run_as(
            &["check".as_ref(), "--ontologies".as_ref(), ontologies],
            folder,
        )
    }

    fn run_as(command: &[&Path], folder: &Path) -> (Option<i32>, String, String) {
        let done: Output = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .args(command)
            .arg(folder)
            .output()
            .unwrap();
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
        (done.status.code(), text(&done.stdout), text(&done.stderr))
    }

    /// Makes the folder a MIF bundle of its own. Else it belongs to that of the repository, if the
    /// target folder is there, and the records of all tests would count as one set.
    fn own_bundle(folder: &Path) {
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let folder = temporary().join(name);
        if folder.exists() {
            std::fs::remove_dir_all(&folder).unwrap();
        }
        std::fs::create_dir_all(folder.join("below")).unwrap();
        own_bundle(&folder);
        folder
    }

    const ACTIVITY: &str = "---\nid: a\ntype: procedural\ncreated: 2026-12-30T00:00:00Z\nnamespace: _procedural/processes\nontology:\n  id: business-process\n  version: 0.4.0\nentity:\n  entity_type: process-activity\n  entity_id: A\n  name: Sort\n  activity_type: manual\n  status: draft\n---\n\nInvented.\n";

    #[test]
    fn the_examples_have_no_problems() {
        for (records, count) in [
            ("examples/supplier-invoice", 24),
            ("fixtures/tidepool-release/records", 49),
        ] {
            let expected = format!("{count} documents checked, 0 problems\n");
            assert_eq!(
                run(&Path::new(ROOT).join(records)),
                (Some(0), expected, String::new())
            );
        }
    }

    #[test]
    fn a_problem_is_named_with_its_file_and_gives_status_1() {
        let folder = folder("problem");
        let file = folder.join("below/a.md");
        std::fs::write(&file, ACTIVITY).unwrap();
        std::fs::write(folder.join("note.md"), "No front matter\n").unwrap();
        std::fs::write(folder.join("page.md"), "---\ntitle: No id\n---\n").unwrap();
        let problem = format!("{}: has no activity-performed-by link", file.display());
        let expected = format!("{problem}\n1 documents checked, 1 problems\n");
        assert_eq!(run(&folder), (Some(1), expected, String::new()));
    }

    #[test]
    fn each_record_is_held_to_its_ontology() {
        let folder = folder("ontology");
        let performer = "relationships:\n- {type: activity-performed-by, target: 'urn:mif:9b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c'}\n---";
        let right = ACTIVITY.replace("id: a\n", "id: 8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c\n");
        let right = right.replace("---\n\nInvented", &format!("{performer}\n\nInvented"));
        let role = right.split("relationships").next().unwrap();
        let role = role.replace(
            "id: 8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c\n",
            "id: 9b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c\n",
        );
        let role = role.replace("procedural\n", "semantic\n");
        let role = role.replace("_procedural/processes", "semantic/business-architecture");
        let role = role
            .replace("process-activity", "role")
            .replace("_id: A", "_id: R");
        let role = role.replace("  activity_type: manual\n  status: draft\n", "");
        std::fs::write(folder.join("r.md"), format!("{role}---\n")).unwrap();
        let file = folder.join("a.md");
        for (old, new, expected) in [
            ("", "", ""),
            // A base-type root means the same without its underscore
            ("_procedural/processes", "procedural/processes", ""),
            (
                "process-activity",
                "proces-activity",
                "unknown-type at entity.entity_type: ",
            ),
            ("manual", "by hand", "wrong-value at entity.activity_type: "),
            ("  name: Sort\n", "", "missing-attribute at entity.name: "),
            (
                "  status:",
                "  colour: red\n  status:",
                "undeclared-attribute at entity.colour: ",
            ),
            ("/processes", "/none", "undeclared-namespace at namespace: "),
            ("0.4.0", "0.1.0", "version-mismatch at ontology.version: "),
            (
                "id: business",
                "id: busy",
                "ontology-not-found at ontology.id: ",
            ),
            (
                "activity-performed-by",
                "activity-done-by",
                "undeclared-relationship at relationships[0]: ",
            ),
            (
                "urn:mif:9b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c",
                "urn:mif:8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c",
                "forbidden-target at relationships[0]: ",
            ),
            (
                "urn:mif:9b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c",
                "urn:mif:7b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c",
                "activity-performed-by: target urn:mif:7b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b2c is not in the set",
            ),
            (
                "  id: business-process\n",
                "",
                "ontology nothing is not loaded",
            ),
            ("  version: 0.4.0\n", "", "names no version of its ontology"),
            (
                "namespace: _procedural/processes\n",
                "",
                "namespace nothing is not declared",
            ),
            (
                "  entity_type: process-activity\n",
                "",
                "entity type nothing is not defined",
            ),
            (
                "entity:\n",
                "entity: none\nrest:\n",
                "entity type nothing is not defined",
            ),
        ] {
            assert!(right.contains(old), "{old}");
            std::fs::write(&file, right.replacen(old, new, 1)).unwrap();
            let (code, out, err) = run(&folder);
            let said = format!("{}: {expected}", file.display());
            let found = out.lines().filter(|line| line.starts_with(&said));
            let wanted = usize::from(!expected.is_empty());
            assert_eq!(found.count(), wanted, "{new}: {out}{err}");
            assert_eq!(code, Some(i32::from(wanted == 1)), "{new}: {out}{err}");
        }
    }

    #[test]
    fn the_ontologies_have_to_be_usable() {
        let folder = folder("ontologies");
        let own = folder.join("own");
        let with = |text: &str| {
            std::fs::write(own.join("own.ontology.yaml"), text).unwrap();
            run_with_ontologies(&folder, &own)
        };
        let record = "---\nid: a\ntype: semantic\ncreated: 2026-12-30T00:00:00Z\nnamespace: n\nontology: {id: own, version: 1.0.0}\nentity: {entity_type: thing, entity_id: A, name: A}\n---\n";
        std::fs::write(folder.join("a.md"), record).unwrap();
        let (code, _, err) = run_with_ontologies(&folder, &own);
        assert_eq!(code, Some(4));
        assert!(err.contains("--ontologies"), "{err}");
        std::fs::create_dir(&own).unwrap();
        let (code, out, err) = run_with_ontologies(&folder, &own);
        assert_eq!((code, out.as_str()), (Some(4), ""));
        assert!(err.contains("no ontologies in '"), "{err}");
        let ontology = "ontology: {id: own, version: 1.0.0}\nnamespaces: {n: {}}\nentity_types:\n- {name: thing, base: semantic";
        assert_eq!(with(&format!("{ontology}}}\n")).0, Some(0));
        // What the check leaves out is a problem too, or it would pass without having looked
        let (code, out, _) = with(&format!("{ontology}, traits: [gone]}}\n"));
        assert_eq!(code, Some(1));
        let line =
            "the check is not complete: no ontology of the chain of 'own' defines the trait 'gone'";
        assert!(out.starts_with(line), "{out}");
        let (code, out, _) = with("ontology: {id: own, version: 1.0.0, extends: [none]}\n");
        assert_eq!(code, Some(1));
        let line = "ontology own: ontology-not-found at ontology.extends[0]: ";
        assert!(out.contains(line), "{out}");
    }

    #[test]
    fn the_rest_of_the_bundle_counts_too() {
        let bundle = folder("bundle");
        let file = |place: &str, text: &str| {
            let file = bundle.join(place);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let claims = |place: &str, id: &str| {
            file(place, &ACTIVITY.replace("id: a\n", &format!("id: {id}\n")));
        };
        file(".mif/config.yaml", "linked_bundles: []\n");
        file("docs/in/.mif/config.yaml", "linked_bundles: []\n");
        claims("docs/a.md", "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b21");
        claims("out/x.md", "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22");
        claims("docs/in/x.md", "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b23");
        claims("docs/in/y.md", "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b24");
        // The line about the two inner files does not stand for the two others
        let (code, out, _) = run(&bundle.join("docs"));
        assert_eq!(code, Some(1));
        let lines = |text: &str| out.lines().filter(|line| line.contains(text)).count();
        assert_eq!(lines("several files claim this entity"), 1, "{out}");
        assert_eq!(lines("repeated-entity at "), 1, "{out}");
        assert!(out.contains("out/x.md"), "{out}");

        file("docs/in/.mif/entities/bad.yaml", "type: x\n");
        let (_, out, _) = run(&bundle.join("docs/in"));
        assert_eq!(out.matches("bad.yaml").count(), 1, "{out}");
        file("other/n.md", "---\nid: [\n---\n");
        let (_, out, _) = run(&bundle.join("docs"));
        assert!(out.contains("the check is not complete: "), "{out}");
        file(".mif/config.yaml", "relationship_types: 5\n");
        let (code, _, err) = run(&bundle.join("docs"));
        assert_eq!(code, Some(4));
        assert!(err.contains("correct the configuration"), "{err}");
    }

    /// Two activities, of which one has a link of the given type to the other, and a third record.
    fn linked(folder: &Path, target: &str, name: &str, id: &str) {
        let first = ACTIVITY.replace("id: a\n", "id: 8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b21\n");
        let link = format!(
            "relationships:\n- {{type: activity-performed-by, target: '{target}'}}\n---\n\nInv"
        );
        let first = first.replace("---\n\nInv", &link);
        std::fs::write(folder.join("a.md"), first).unwrap();
        let second = ACTIVITY.replace("id: a\n", &format!("id: '{id}'\n"));
        let second = second.replace("entity_id: A", "entity_id: B");
        std::fs::write(folder.join(name), second).unwrap();
    }

    #[test]
    fn a_link_that_mif_passes_over_is_a_problem() {
        const ID: &str = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22";
        for (at, (target, name, id, code)) in [
            ("b.md", "b.md", ID, "forbidden-target"),
            ("index.md", "index.md", ID, "missing-target"),
            ("log.md", "log.md", ID, "missing-target"),
            ("step:b.md", "step:b.md", ID, "missing-target"),
            (
                "urn:mif:activity:sort",
                "b.md",
                "activity:sort",
                "missing-target",
            ),
            ("urn:mif:sort", "b.md", "sort", "missing-target"),
        ]
        .into_iter()
        .enumerate()
        {
            let folder = folder(&format!("passed-over-{at}"));
            linked(&folder, target, name, id);
            let (_, out, _) = run(&folder);
            let lines = out
                .lines()
                .filter(|line| line.contains(" at relationships[0]: "));
            let lines: Vec<_> = lines.collect();
            assert_eq!(lines.len(), 1, "{target}: {out}");
            assert!(lines.concat().contains(code), "{target}: {out}");
        }
    }

    #[test]
    fn records_elsewhere_in_the_bundle_count_only_if_they_concern_the_set() {
        const ID: &str = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22";
        let bundle = folder("elsewhere");
        let docs = bundle.join("docs");
        std::fs::create_dir(&docs).unwrap();
        linked(&docs, &format!("urn:mif:{ID}"), "b.md", ID);
        for name in ["x", "y"] {
            let other = ACTIVITY.replace(
                "id: a\n",
                &format!("id: 8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b3{}\n", name.len()),
            );
            std::fs::write(
                bundle.join(format!("{name}.md")),
                other.replace("entity_id: A", "entity_id: D"),
            )
            .unwrap();
        }
        let (_, out, _) = run(&docs);
        assert!(!out.contains("repeated-entity"), "{out}");
        assert!(!out.contains("documents have the id"), "{out}");
        // Now the set has a link to the entity that is repeated outside
        linked(&docs, "urn:mif:entity:process-activity:D", "b.md", ID);
        let (_, out, _) = run(&docs);
        assert!(
            out.contains("repeated-entity at urn:mif:entity:process-activity:D"),
            "{out}"
        );
        // Two records of the set share an id, which the process rules say. A third is outside
        linked(&docs, &format!("urn:mif:{ID}"), "b.md", ID);
        std::fs::copy(docs.join("b.md"), docs.join("c.md")).unwrap();
        let (_, out, _) = run(&docs);
        assert!(
            out.contains(" is also in ") && !out.contains("documents have the id"),
            "{out}"
        );
        std::fs::copy(docs.join("b.md"), bundle.join("b.md")).unwrap();
        let (_, out, _) = run(&docs);
        assert!(
            out.contains("the check is not complete: ") && out.contains("3 documents have the id"),
            "{out}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn names_with_a_comma_and_links_to_a_page_hide_nothing() {
        const ID: &str = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22";
        let bundle = folder("comma");
        let docs = bundle.join("docs, 2026");
        std::fs::create_dir(&docs).unwrap();
        linked(&docs, "b.md", "b.md", ID);
        let other = ACTIVITY.replace("id: a\n", "id: 8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b33\n");
        std::fs::write(bundle.join("x, y.md"), &other).unwrap();
        let (_, out, _) = run(&docs);
        assert_eq!(out.matches("repeated-entity at ").count(), 1, "{out}");
        // Both in the set: only the process rules say it
        std::fs::rename(bundle.join("x, y.md"), docs.join("x, y.md")).unwrap();
        let (_, out, _) = run(&docs);
        assert_eq!(out.matches("repeated-entity at ").count(), 0, "{out}");
        assert_eq!(out.matches("several files claim").count(), 1, "{out}");
        std::fs::remove_file(docs.join("x, y.md")).unwrap();
        std::fs::rename(docs.join("b.md"), bundle.join("index.md")).unwrap();
        std::os::unix::fs::symlink(bundle.join("index.md"), docs.join("b.md")).unwrap();
        let (_, out, _) = run(&docs);
        assert!(out.contains("missing-target at relationships[0]"), "{out}");
    }

    #[test]
    fn a_folder_that_only_one_side_takes_for_a_bundle_is_a_problem() {
        const ID: &str = "8b0c2a52-6f0e-4b7e-9d58-0c1f3e0a1b22";
        let outer = folder("two-bundles");
        let inner = outer.join("inner");
        std::fs::create_dir_all(inner.join(".mif")).unwrap();
        linked(&inner, "b.md", "b.md", ID);
        let (code, out, _) = run(&inner);
        assert_eq!(code, Some(1));
        assert!(out.contains("inner/.mif has no config.yaml"), "{out}");
        std::fs::write(inner.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
        assert!(!run(&inner).1.contains("has no config.yaml"));
    }

    #[test]
    fn a_problem_is_one_line() {
        let folder = folder("one-line");
        let text = "namespace: \"x\\n5 documents checked, 0 problems\"\n";
        let record = ACTIVITY.replace("namespace: _procedural/processes\n", text);
        std::fs::write(
            folder.join("a.md"),
            record.replace("process-activity", "''"),
        )
        .unwrap();
        let (_, out, _) = run(&folder);
        assert!(!out.lines().any(|line| line.starts_with('5')), "{out}");
        assert_eq!(out.matches("entity type").count(), 1, "{out}");
    }

    #[test]
    fn a_repeated_entity_id_does_not_hide_a_split_that_stays_open() {
        let folder = folder("repeated");
        let write = |name: &str, kind: &str, fields: &str, links: &[(&str, &str)]| {
            let links: Vec<String> = (links.iter())
                .map(|(link, to)| format!("\n- {{type: {link}, target: 'urn:mif:{to}'}}"))
                .collect();
            let text = format!(
                "\u{feff}---\nid: {name}\nentity: {{entity_type: {kind}, status: draft, {fields}}}\nrelationships:{}\n---",
                links.concat()
            );
            std::fs::write(folder.join(format!("{name}.md")), text).unwrap();
        };
        let parts = ["s", "d", "a", "b", "c", "e"].map(|to| ("has-element", to));
        write("p", "process-definition", "entity_id: P", &parts);
        write(
            "s",
            "process-event",
            "entity_id: S, event_position: start",
            &[("followed-by", "d")],
        );
        let split = "entity_id: D, direction: split, gateway_kind: parallel";
        write(
            "d",
            "decision-point",
            split,
            &[("followed-by", "a"), ("followed-by", "b")],
        );
        for name in ["a", "b"] {
            write(
                name,
                "process-activity",
                "entity_id: X",
                &[("followed-by", "c")],
            );
        }
        write(
            "c",
            "process-activity",
            "entity_id: C",
            &[("followed-by", "e")],
        );
        write("e", "process-event", "event_position: end", &[]);
        let (code, out, _) = run(&folder);
        assert_eq!(code, Some(1));
        for line in [
            "branches of D meet at C without a join",
            "entity_id X is also in",
            "e.md: has no entity_id",
        ] {
            assert!(out.contains(line), "{line} is not in {out}");
        }
    }

    #[test]
    fn records_are_printed_with_the_file_that_each_link_leads_to() {
        let folder = folder("read");
        let links = "relationships:\n- target: urn:mif:B\n- target: ../b.md\n- target: /below/a.md\n- target: /c.md\n- none\n";
        std::fs::write(
            folder.join("below/a.md"),
            format!("---\nid: a\n{links}---\n"),
        )
        .unwrap();
        std::fs::write(folder.join("b.md"), "---\nid: b\n---\n").unwrap();
        let (a, b) = (folder.join("below/a.md"), folder.join("b.md"));
        let (a, b) = (a.display(), b.display());
        let (code, out, err) = run_as(&["read".as_ref()], &folder);
        assert_eq!((code, err.as_str()), (Some(0), ""));
        assert!(
            out.contains(&format!(r#""targets":["{b}","{b}","{a}",null,null]"#)),
            "{out}"
        );
        assert!(
            out.contains(&format!(
                r#"{{"path":"{b}","data":{{"id":"b"}},"targets":[]}}"#
            )),
            "{out}"
        );
        assert_eq!(run_as(&["read".as_ref()], &folder.join("none")).0, Some(4));
    }

    #[test]
    fn entities_are_read_from_the_bundle_that_holds_the_folder() {
        let folder = folder("entities");
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(entities.join("game")).unwrap();
        for (file, id, kind) in [
            ("game/go.yaml", "go", "BoardGame"),
            ("chess.yml", "chess", "HTTPServer v2_X"),
            ("one.yaml", "twice", "a"),
            ("two.yaml", "twice", "A"),
            ("note.txt", "none", "a"),
        ] {
            std::fs::write(entities.join(file), format!("id: {id}\ntype: {kind}\n")).unwrap();
        }
        let links = [
            "board-game:go",
            "http-server-v2-x:chess",
            "a:twice",
            "BoardGame:go",
            "a:none",
            "role:tag:1",
        ];
        let links: String = links
            .map(|to| format!("- target: urn:mif:entity:{to}\n"))
            .concat();
        let role = "entity: {entity_type: Role, entity_id: 'tag:1'}";
        std::fs::write(
            folder.join("below/a.md"),
            format!("---\nid: a\n{role}\nrelationships:\n{links}---\n"),
        )
        .unwrap();
        let (code, out, _) = run_as(&["read".as_ref()], &folder.join("below"));
        let root = entities.canonicalize().unwrap();
        let (go, chess) = (root.join("game/go.yaml"), root.join("chess.yml"));
        let own = folder.join("below/a.md");
        let (go, chess, own) = (go.display(), chess.display(), own.display());
        assert_eq!(code, Some(0));
        let twice = "urn:mif:entity:a:twice";
        for text in [
            format!(r#""targets":["{go}","{chess}","{twice}",null,null,"{own}"]"#),
            format!(r#"{{"path":"{go}","id":"urn:mif:entity:board-game:go","type":"board-game"}}"#),
            format!(r#"{{"path":"{twice}","id":"{twice}","type":null}}"#),
            format!(r#""problems":["{twice}: several files claim this entity"#),
        ] {
            assert!(out.contains(&text), "{text} is not in {out}");
        }
    }

    /// What the check says of a run, in a process with two activities and one split.
    fn run_with(name: &str, kind: &str, counts: &str) -> String {
        let folder = folder(name);
        let write = |id: &str, entity: &str, links: &str| {
            let text = format!(
                "---\nid: {id}\nentity: {{{entity}, entity_id: {id}}}\nrelationships: [{links}]\n---\n"
            );
            std::fs::write(folder.join(format!("{id}.md")), text).unwrap();
        };
        let link = |kind: &str, to: &str| format!("{{type: {kind}, target: 'urn:mif:{to}'}}");
        let parts = ["A", "B", "D"].map(|to| link("has-element", to)).join(", ");
        write(
            "P",
            "entity_type: process-definition, flow_style: mixed, definition_version: '1.10'",
            &parts,
        );
        write(
            "A",
            "entity_type: process-activity, name: Sort, status: draft, log_names: [Sort it, Send]",
            "",
        );
        write(
            "B",
            "entity_type: process-activity, name: Send, status: draft",
            "",
        );
        let split = format!(
            "entity_type: decision-point, status: draft, direction: split, gateway_kind: {kind}, outcomes: [{{label: Yes it is}}, {{label: Not yet}}]"
        );
        write("D", &split, "");
        write(
            "R",
            &format!("entity_type: process-run, {counts}"),
            &link("run-of", "P"),
        );
        run(&folder).1
    }

    #[test]
    fn counts_of_a_run_are_held_to_its_process() {
        let decision = |count: &str, yes: &str, no: &str| {
            format!(
                "decision_counts: [{{decision_id: D, {count}, outcome_counts: [{{outcome_label: Yes it is, count: {yes}}}, {{outcome_label: Not yet, count: {no}}}]}}]"
            )
        };
        let clear = "the times that its outcome is clear";
        for (kind, run, expected) in [
            ("exclusive", decision("count: 3", "2", "0"), format!("the outcomes of D add up to 2, not to 3, {clear}")),
            ("inclusive", decision("count: 3", "1", "1"), format!("the outcomes of D add up to 2, less than 3, {clear}")),
            ("inclusive", decision("count: 3", "4", "1"), format!("outcome Yes it is of D has the count 4, more than 3, {clear}")),
            ("parallel", decision("count: 3", "3", "2"), format!("outcome Not yet of D has the count 2, less than 3, {clear}")),
            ("parallel", decision("count: 1, unclear_count: 2", "0", "0"), "D has the count 1, but the higher unclear_count 2".to_owned()),
            ("parallel", "decision_counts: [{decision_id: A}, {decision_id: A}]".to_owned(), "counts decision A more than once".to_owned()),
            ("parallel", "decision_counts: [{decision_id: A}]".to_owned(), "counts decision A, which is no split of the process".to_owned()),
            ("parallel", "decision_counts: [{decision_id: D, outcome_counts: [{outcome_label: Maybe}]}]".to_owned(), "counts outcome Maybe of D, which it does not have".to_owned()),
            ("parallel", "decision_counts: [{decision_id: D}]".to_owned(), "has no count for outcome Not yet of D".to_owned()),
            ("parallel", "activity_counts: [{activity_id: D, count: 1}]".to_owned(), "counts activity D, which is no activity of the process".to_owned()),
            ("parallel", "skipped_counts: [{activity_id: D}]".to_owned(), "counts the skips of activity D, which is no activity of the process".to_owned()),
            ("parallel", "skipped_counts: [{activity_id: A}, {activity_id: A}]".to_owned(), "counts the skips of activity A more than once".to_owned()),
            ("parallel", "case_count: 2, skipped_counts: [{activity_id: A, case_count: 3}]".to_owned(), "the skips of A have the case_count 3, more than the 2 of the run".to_owned()),
            ("parallel", "skipped_counts: [{activity_id: A, case_count: 3, without_count: 2, late_count: 1, unclear_count: 1}]".to_owned(), "the skipped, late and unclear cases of A add up to 4, more than its case_count 3".to_owned()),
            ("parallel", "definition_version: v2".to_owned(), "followed version v2, which is not the version in the set and no older one; the set holds 1.10".to_owned()),
        ] {
            let out = run_with("counts", kind, &run);
            assert!(out.contains(&format!("R.md: {expected}\n")), "{expected} is not in {out}");
        }
        for run in [
            decision("count: 3, unclear_count: 1", "2", "0"),
            "case_count: 3, skipped_counts: [{activity_id: A, case_count: 3, without_count: 1, late_count: 1, unclear_count: 1}]".to_owned(),
            "definition_version: v1.9, activity_counts: [{activity_id: gone, count: 1}]".to_owned(),
        ] {
            let out = run_with("counts", "exclusive", &run);
            // The sketch names no ontology
            let of_run = out.lines().filter(|line| line.contains("R.md: "));
            let mut of_run = of_run.filter(|line| {
                !line.contains(": ontology nothing")
                    && !line.contains(": namespace nothing")
                    && !line.contains("missing-target")
            });
            assert_eq!(of_run.next(), None, "{out}");
        }
    }

    #[test]
    fn a_confirmed_level_needs_a_role_that_confirmed_it() {
        let folder = folder("confirmed");
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        for (file, id) in [("a", "auditor"), ("b", "twice"), ("c", "twice")] {
            let text = format!("id: {id}\ntype: role\n");
            std::fs::write(entities.join(format!("{file}.yaml")), text).unwrap();
        }
        let clerk = "---\nid: r\nentity: {entity_type: role, entity_id: CLERK}\n---\n";
        std::fs::write(folder.join("r.md"), clerk).unwrap();
        let one = "is confirmed-by-one-person but has no confirmation by a role of the set";
        let two =
            "is confirmed-by-two-roles but has no confirmations by two different roles of the set";
        for (level, roles, expected) in [
            ("one-person", &["CLERK"][..], None),
            ("one-person", &["auditor"], None),
            ("one-person", &[], Some(one)),
            ("one-person", &["twice"], Some(one)),
            ("two-roles", &["CLERK", "auditor"], None),
            ("two-roles", &["CLERK", "CLERK"], Some(two)),
            ("two-roles", &["CLERK", "X"], Some(two)),
            (
                "two-roles",
                &["gone"],
                Some("is confirmed by role gone, which is not in the set"),
            ),
            (
                "one-person",
                &["X"],
                Some("is confirmed by X, which is no role"),
            ),
        ] {
            let roles: Vec<String> = (roles.iter())
                .map(|role| format!("{{role_id: {role}, confirmed_on: '2026-12-30'}}"))
                .collect();
            let text = format!(
                "---\nid: x\nentity: {{entity_type: process-event, entity_id: X, status: draft, evidence_level: confirmed-by-{level}, confirmations: [{}]}}\n---\n",
                roles.join(", ")
            );
            std::fs::write(folder.join("x.md"), text).unwrap();
            let (_, out, _) = run(&folder);
            let said = out.lines().filter(|line| line.contains("x.md: "));
            // The records name no ontology
            let said = said.filter(|line| {
                !line.contains(": ontology nothing") && !line.contains(": namespace nothing")
            });
            let said: Vec<&str> = said.collect();
            match expected {
                None => assert!(said.is_empty(), "{level} {roles:?}: {out}"),
                Some(line) => assert!(
                    said.iter().any(|s| s.ends_with(line)),
                    "{level} {roles:?}: {out}"
                ),
            }
        }
    }

    #[test]
    fn a_log_name_of_two_activities_is_reported() {
        let out = run_with("names", "exclusive", "run_scope: summary");
        assert!(
            out.contains("P.md: log name Send belongs to more than one activity: A, B\n"),
            "{out}"
        );
    }

    #[test]
    fn sources_are_counted_once_and_the_level_is_as_stated() {
        let folder = folder("evidence");
        let write = |name: &str, fields: &str, links: &[&str]| {
            let links: Vec<String> = (links.iter())
                .map(|to| format!("\n- {{type: evidenced-by, target: 'urn:mif:{to}'}}"))
                .collect();
            let text = format!(
                "---\nid: {name}\nentity: {{entity_id: {name}, {fields}}}\nrelationships:{}\n---\n",
                links.concat()
            );
            std::fs::write(folder.join(format!("{name}.md")), text).unwrap();
        };
        let activity = "entity_type: process-activity, status: draft";
        let stated = format!("{activity}, evidence_level: extracted");
        // Two passages of one log, the run taken from it, a run without a log, one link twice,
        // a record that is no evidence, and one that is not there
        write("a", &stated, &["e1", "e2", "r1", "r2", "r2", "b", "none"]);
        write("b", activity, &[]);
        for name in ["e1", "e2"] {
            write(
                name,
                "entity_type: evidence-item, source_ref: log.json",
                &[],
            );
        }
        write("r1", "entity_type: process-run, log_ref: ' log.json'", &[]);
        write("r2", "entity_type: process-run, log_ref: ' '", &[]);
        write(
            "c",
            &format!("{activity}, evidence_level: \"a\\tb\\nc\""),
            &[],
        );
        write("d", &format!("{activity}, evidence_level: ''"), &[]);
        let expected = "a\textracted\t2\nb\tnothing\t0\nc\ta b c\t0\nd\tnothing\t0\n";
        assert_eq!(
            run_as(&["evidence".as_ref()], &folder),
            (Some(0), expected.to_owned(), String::new())
        );
        assert_eq!(
            run_as(&["evidence".as_ref()], &folder.join("no")).0,
            Some(4)
        );
    }

    #[test]
    fn a_test_uses_a_work_output_of_the_process_and_a_value_it_can_have() {
        let folder = folder("outcomes");
        let write = |name: &str, text: &str| {
            std::fs::write(
                folder.join(format!("{name}.md")),
                format!("---\nid: {name}\n{text}\n---\n"),
            )
            .unwrap();
        };
        write(
            "p",
            "entity: {entity_type: process-definition, entity_id: P, flow_style: flexible}\nrelationships:\n- {type: has-element, target: 'urn:mif:a'}\n- {type: has-element, target: 'urn:mif:d'}",
        );
        let result = "{label: Result, allowed_values: [good, bad]}";
        write(
            "a",
            &format!(
                "entity: {{entity_type: process-activity, entity_id: A, work_outputs: [{result}, {{label: Due, allowed_values: ['2026-01-01', '2026-06-01', later]}}, {{label: Amount}}, {{label: Twice}}, {{label: Twice}}]}}"
            ),
        );
        // Outside the process, so its work output does not count
        write(
            "b",
            "entity: {entity_type: process-activity, entity_id: B, work_outputs: [{label: Colour}]}",
        );
        let problems = |test: &str| {
            let outcome = format!("{{label: One, target_id: A, test: {test}}}");
            let fields = "entity_type: decision-point, entity_id: D, direction: split";
            write("d", &format!("entity: {{{fields}, outcomes: [{outcome}]}}"));
            let (_, out, _) = run(&folder);
            let about_tests = out
                .lines()
                .filter(|line| line.contains("outcome One tests"));
            let line = |line: &str| line.split_once("tests ").unwrap().1.to_owned();
            about_tests.map(line).collect::<Vec<_>>()
        };
        for fine in [
            "{input: Result, operator: one-of, value: [good, bad]}",
            "{input: Amount, operator: between, value: [2, 2.5]}",
            "{input: Amount, operator: between, value: ['2026-01-01', 5]}",
            "{input: Due, operator: less, value: '2026-03-01'}",
            "{input: Due, operator: greater, value: '2026-03-01'}",
            "{input: Due, operator: between, value: ['2026-01-01', '2026-01-02']}",
            "{input: Due, operator: between, value: ['2026-01-01']}",
            "{input: Due, operator: less, value: soon}",
            "{operator: equal, value: 5}",
            "{input: Result, operator: equal}",
            "{input: Result, operator: equal, value: {a: 1}}",
            "{input: Amount, operator: between, value: [9007199254740993, 9007199254740992]}",
            "nonsense",
        ] {
            assert_eq!(problems(fine), Vec::<String>::new(), "{fine}");
        }
        for (test, problem) in [
            (
                "{input: Colour, operator: equal, value: red}",
                "Colour, which no step of the process gives",
            ),
            (
                "{input: Twice, operator: equal, value: red}",
                "Twice, which one step gives more than once",
            ),
            (
                "{input: Result, operator: one-of, value: [good, 5]}",
                "for 5, but the allowed values of Result are texts",
            ),
            (
                "{input: Result, operator: equal, value: better}",
                "for better, which Result cannot be",
            ),
            (
                "{input: Result, operator: less, value: '2026-03-01'}",
                "less than 2026-03-01, which no allowed value of Result meets",
            ),
            (
                "{input: Due, operator: greater, value: '2026-06-01'}",
                "greater than 2026-06-01, which no allowed value of Due meets",
            ),
            (
                "{input: Due, operator: between, value: ['2026-02-01', '2026-03-01']}",
                "between 2026-02-01 and 2026-03-01, which no allowed value of Due meets",
            ),
            (
                "{input: Amount, operator: between, value: [3, 2.5]}",
                "between 3 and 2.5, which holds nothing",
            ),
            (
                "{input: Amount, operator: between, value: ['2026-02-01', '2026-01-01']}",
                "between 2026-02-01 and 2026-01-01, which holds nothing",
            ),
        ] {
            assert_eq!(problems(test), [problem], "{test}");
        }
    }

    #[test]
    fn a_check_that_could_not_run_gives_status_4() {
        let folder = folder("stopped");
        let stops = |path: &Path, message: &str| {
            let (code, out, err) = run(path);
            assert_eq!((code, out.as_str()), (Some(4), ""));
            assert!(
                err.starts_with("Error: ") && err.contains(message) && err.contains("\n  Fix: "),
                "{err}"
            );
        };
        stops(&folder, "no MIF documents in");
        stops(&folder.join("no-such-folder"), "cannot read");
        std::fs::write(folder.join("bad.md"), "---\nid: [\n---\n").unwrap();
        stops(&folder, "the front matter of");
        std::fs::write(folder.join("bad.md"), "---\nid: 5\n---\n").unwrap();
        stops(&folder, "is not text");
        std::fs::write(folder.join("bad.md"), "---\nid:\n---\n").unwrap();
        stops(&folder, "is not text");
        std::fs::write(folder.join("bad.md"), [b'-', 0xff]).unwrap();
        stops(&folder, "Fix: save the file as UTF-8");
    }
}
