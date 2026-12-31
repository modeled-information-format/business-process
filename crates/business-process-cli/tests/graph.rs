//! `business-process graph` and `business-process context`. `tests/test_graph.py` compares the graph with that of another
//! JSON-LD program; here are the bytes, the files and the faults.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod graph {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use crate::temporary::temporary;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A folder with the supplier invoice example. `name` gives each file its new name.
    fn invoice(test: &str, name: impl Fn(&str) -> String) -> PathBuf {
        let folder = temporary().join(format!("graph-{test}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
        for one in std::fs::read_dir(root().join("examples/supplier-invoice")).unwrap() {
            let one = one.unwrap();
            let new = name(one.file_name().to_str().unwrap());
            std::fs::copy(one.path(), folder.join(new)).unwrap();
        }
        folder
    }

    fn change(file: &Path, old: &str, new: &str) {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(text.contains(old), "the fault cannot be planted");
        std::fs::write(file, text.replacen(old, new, 1)).unwrap();
    }

    fn run(words: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.current_dir(root()).args(words).output().unwrap()
    }

    fn graph(folder: &Path, more: &[&str]) -> Output {
        let mut words = vec!["graph", folder.to_str().unwrap()];
        words.extend(more);
        run(&words)
    }

    fn text(bytes: &[u8]) -> &str {
        std::str::from_utf8(bytes).unwrap()
    }

    #[test]
    fn the_supplier_invoice_becomes_a_graph_with_all_its_records_and_links() {
        let folder = root().join("examples/supplier-invoice");
        let done = graph(&folder, &[]);
        assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
        // 24 files, with 57 entries in their `relationships`
        assert!(text(&done.stderr).starts_with("24 records, 57 links, "));
        let lines: Vec<&str> = text(&done.stdout).lines().collect();
        assert!(lines.is_sorted());
        let own = "<urn:mif:bd45a4e3-9155-57a5-b53a-72f624a51053>";
        let link = "<https://mif-spec.dev/ns/ontology/business-process/relationship/followed-by>";
        for expected in [
            format!("{own} {link} <urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058> ."),
            format!("{own} {link} <urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6> ."),
            format!(
                "{own} <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://mif-spec.dev/ns/entityType/decision-point> ."
            ),
        ] {
            assert!(lines.contains(&expected.as_str()), "{expected}");
        }
    }

    #[test]
    fn the_same_records_give_the_same_bytes_whatever_the_order_of_files_and_links() {
        let first = graph(&root().join("examples/supplier-invoice"), &[]).stdout;
        assert!(!first.is_empty());
        let folder = invoice("order", |name| {
            let turned: String = name.trim_end_matches(".md").chars().rev().collect();
            format!("{turned}.md")
        });
        let (approve, reject) = (
            "- type: followed-by\n  target: urn:mif:2c221e30-486d-5e33-9f0b-95b6f9d99058\n",
            "- type: followed-by\n  target: urn:mif:a89586d3-4814-538f-a9c1-e6068c96f0a6\n",
        );
        let (old, new) = (format!("{approve}{reject}"), format!("{reject}{approve}"));
        change(&folder.join("1d-yap.md"), &old, &new);
        assert!(graph(&folder, &[]).stdout == first);
    }

    #[test]
    fn the_mappings_and_an_own_file_can_be_asked_for() {
        let folder = invoice("out", str::to_owned);
        let out = folder.join("graph.nt");
        let more = [
            "--mappings",
            "ontologies/business-process.mappings.ttl",
            "--out",
            out.to_str().unwrap(),
        ];
        let done = graph(&folder, &more);
        assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
        assert!(done.stdout.is_empty());
        let made = std::fs::read_to_string(&out).unwrap();
        let mapping = "<https://mif-spec.dev/ns/ontology/business-process/relationship/followed-by> <http://www.w3.org/2004/02/skos/core#closeMatch> <https://w3id.org/pko#nextStep> .";
        assert!(made.lines().any(|line| line == mapping));
        // A second run does not write over the file
        assert_eq!(graph(&folder, &more).status.code(), Some(3));
        assert_eq!(std::fs::read_to_string(&out).unwrap(), made);
    }

    #[test]
    fn records_with_a_problem_give_no_graph() {
        let folder = invoice("problem", str::to_owned);
        change(
            &folder.join("pay-a1.md"),
            "  status:",
            "  colour: red\n  status:",
        );
        let done = graph(&folder, &[]);
        assert_eq!(done.status.code(), Some(1));
        assert!(done.stdout.is_empty());
        assert!(text(&done.stderr).contains("undeclared-attribute at entity.colour"));
        assert!(
            text(&done.stderr).contains("There is no graph, because the check found 1 problems")
        );
    }

    #[test]
    fn what_no_context_knows_is_named_as_not_in_the_graph() {
        let folder = invoice("lost", str::to_owned);
        change(
            &folder.join("pay-a1.md"),
            "provenance:\n",
            "provenance:\n  colour: red\n",
        );
        let done = graph(&folder, &[]);
        assert_eq!(done.status.code(), Some(1), "{}", text(&done.stderr));
        assert!(text(&done.stderr).contains("pay-a1.md: provenance.colour\n"));
        assert!(!text(&done.stdout).contains("\"red\""));
    }

    #[test]
    fn a_source_with_a_space_in_it_is_kept() {
        let folder = invoice("source", str::to_owned);
        change(
            &folder.join("pay-a1.md"),
            "sourceRef: invented-example",
            "sourceRef: two words.md",
        );
        let done = graph(&folder, &[]);
        assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
        assert!(text(&done.stdout).contains("<https://records.invalid/two%20words.md>"));
    }

    #[test]
    fn a_source_that_only_looks_like_an_address_is_kept() {
        for (name, source, kept) in [
            (
                "colon",
                "'Interview 3: clerk'",
                "https://records.invalid/Interview%203%3A%20clerk",
            ),
            (
                "percent",
                "50% done",
                "https://records.invalid/50%25%20done",
            ),
            ("whole", "urn:example:sop", "urn:example:sop"),
        ] {
            let folder = invoice(name, str::to_owned);
            let new = format!("sourceRef: {source}");
            change(
                &folder.join("pay-a1.md"),
                "sourceRef: invented-example",
                &new,
            );
            let done = graph(&folder, &[]);
            assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
            assert!(
                text(&done.stdout).contains(&format!("<{kept}>")),
                "{source}"
            );
        }
    }

    #[test]
    fn an_entity_with_a_space_in_its_id_is_kept() {
        let folder = invoice("entity", str::to_owned);
        let entities = folder.join(".mif/entities");
        std::fs::create_dir_all(&entities).unwrap();
        std::fs::write(
            entities.join("clerk.yaml"),
            "id: Night clerk\ntype: role\nname: Night clerk\n",
        )
        .unwrap();
        let old =
            "- type: activity-performed-by\n  target: urn:mif:9f373705-43af-5982-9d0a-0dfbb902451c";
        let new = "- type: activity-performed-by\n  target: urn:mif:entity:role:Night clerk";
        change(&folder.join("pay-a1.md"), old, new);
        let entity = "entities:\n- name: Jane\n  entity:\n    '@id': urn:mif:entity:person:Jane Doe\nprovenance:\n";
        change(&folder.join("pay-a1.md"), "provenance:\n", entity);
        let done = graph(&folder, &[]);
        assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
        assert!(text(&done.stderr).starts_with("24 records, 57 links, "));
        for kept in [
            "<urn:mif:entity:role:Night%20clerk>",
            "<urn:mif:entity:person:Jane%20Doe>",
        ] {
            assert!(text(&done.stdout).contains(kept), "{kept}");
        }
    }

    #[test]
    fn what_cannot_be_used_stops_the_command() {
        let folder = invoice("wrong", str::to_owned);
        let wrong = folder.join("wrong.ttl");
        std::fs::write(&wrong, "<a> <b").unwrap();
        let empty = folder.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        for (done, words) in [
            (
                graph(&folder, &["--mappings", wrong.to_str().unwrap()]),
                "the mappings cannot be used",
            ),
            (
                graph(&folder, &["--mappings", "nowhere.ttl"]),
                "cannot read 'nowhere.ttl'",
            ),
            (
                graph(&folder, &["--ontologies", empty.to_str().unwrap()]),
                "Fix: ",
            ),
            (graph(&empty, &[]), "no MIF documents in"),
            (
                run(&["context", "--ontology", "nothing"]),
                "ontology 'nothing' not found",
            ),
        ] {
            assert_eq!(done.status.code(), Some(4), "{words}");
            assert!(done.stdout.is_empty(), "{words}");
            assert!(text(&done.stderr).contains(words), "{}", text(&done.stderr));
        }
    }

    #[test]
    fn a_name_keeps_the_address_of_the_ontology_that_it_comes_from() {
        let folder = temporary().join("graph-owners");
        std::fs::create_dir_all(&folder).unwrap();
        // Pond and marsh know nothing of each other. The island joins them, and the harbor extends that
        for (id, extends, names) in [
            ("pond", "[]", ["tends", "swims-in"]),
            ("marsh", "[]", ["tends", "sinks-in"]),
            ("island", "[pond, marsh]", ["swims-in", "rows-to"]),
            ("harbor", "[island]", ["tends", "rows-to"]),
        ] {
            let mut content = format!(
                "ontology:\n  id: {id}\n  version: 1.0.0\n  extends: {extends}\nrelationships:\n"
            );
            for name in names {
                content += "  ";
                content += name;
                content += ":\n    description: Invented\n";
            }
            std::fs::write(folder.join(format!("{id}.ontology.yaml")), content).unwrap();
        }
        let done = run(&[
            "context",
            "--ontology",
            "harbor",
            "--ontologies",
            folder.to_str().unwrap(),
        ]);
        assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
        for (name, from) in [
            ("tends", "island"),
            ("swims-in", "pond"),
            ("sinks-in", "marsh"),
            ("rows-to", "island"),
        ] {
            let address = format!("https://mif-spec.dev/ns/ontology/{from}/relationship/{name}\"");
            assert!(
                text(&done.stdout).contains(&address),
                "{name}: {}",
                text(&done.stdout)
            );
        }
    }

    #[test]
    fn the_context_in_the_repository_is_that_of_the_ontology() {
        let file = root().join("ontologies/business-process.context.jsonld");
        let now = run(&["context"]).stdout;
        let kept = std::fs::read(file).unwrap();
        assert!(
            kept == now,
            "run `business-process context` again and keep what it writes"
        );
    }
}
