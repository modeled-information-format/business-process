//! `business-process import-bpmn`: what it refuses, and files that a person or a tool has changed.

#[cfg(test)]
mod import_bpmn {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::Value;

    const START: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:mif="urn:mif:business-process" targetNamespace="x">"#;

    fn place(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("import-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir(&folder).unwrap();
        folder
    }

    fn run(folder: &Path, content: &[u8], id: &str, source_ref: &str) -> Output {
        let file = folder.join("file.bpmn");
        std::fs::write(&file, content).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.arg("import-bpmn").arg(file);
        command.arg("--out").arg(folder.join("out"));
        command.args(["--id", id, "--source-ref", source_ref]);
        command.output().unwrap()
    }

    fn taken(name: &str, process: &str) -> (PathBuf, Value) {
        let folder = place(name);
        let text = format!("{START}<process id=\"P\" name=\"P\">{process}</process></definitions>");
        let done = run(&folder, text.as_bytes(), "FILE", "invented");
        assert!(done.status.success(), "{done:?}");
        (
            folder.join("out"),
            serde_json::from_slice(&done.stdout).unwrap(),
        )
    }

    fn elements(report: &Value, part: &str, what: &str) -> Value {
        let all = report[part].as_array().unwrap();
        let mut all = all.iter();
        let one = all.find(|one| one["what"].as_str().unwrap().contains(what));
        one.map_or(Value::Null, |one| one["elements"].clone())
    }

    #[test]
    fn a_file_that_cannot_be_used_leaves_no_records() {
        let process =
            |inner: &str| format!("{START}<process id=\"P\">{inner}</process></definitions>");
        let good = process("");
        let cases: [(&str, Vec<u8>, &str, &str, &str); 9] = [
            ("latin", b"<a>\xe9</a>".to_vec(), "F", "x", "UTF-8"),
            (
                "cut",
                good.as_bytes()[..60].to_vec(),
                "F",
                "x",
                "not valid XML",
            ),
            (
                "doctype",
                b"<!DOCTYPE a [<!ENTITY b SYSTEM \"file:///etc/hosts\">]><a>&b;</a>".to_vec(),
                "F",
                "x",
                "DOCTYPE",
            ),
            ("other", b"<definitions/>".to_vec(), "F", "x", "no BPMN 2.0"),
            (
                "empty",
                format!("{START}</definitions>").into_bytes(),
                "F",
                "x",
                "no process",
            ),
            (
                "twice",
                process("<task id=\"A\" name=\"a\"/><task id=\"A\" name=\"b\"/>").into_bytes(),
                "F",
                "x",
                "the id 'A'",
            ),
            ("used", good.clone().into_bytes(), "P", "x", "--id 'P'"),
            ("blank", good.clone().into_bytes(), " ", "x", "--id ' '"),
            (
                "nowhere",
                good.clone().into_bytes(),
                "F",
                " ",
                "--source-ref",
            ),
        ];
        for (name, content, id, source_ref, problem) in cases {
            let folder = place(name);
            let done = run(&folder, &content, id, source_ref);
            let told = String::from_utf8(done.stderr).unwrap();
            assert_eq!(done.status.code(), Some(4), "{name}: {told}");
            assert!(told.contains(problem) && told.contains("Fix: "), "{told}");
            assert!(done.stdout.is_empty() && !folder.join("out").exists());
        }
    }

    #[test]
    fn a_folder_that_is_there_is_never_touched() {
        let folder = place("there");
        std::fs::create_dir(folder.join("out")).unwrap();
        let done = run(&folder, b"", "F", "x");
        assert_eq!(done.status.code(), Some(3), "{done:?}");
        assert_eq!(std::fs::read_dir(folder.join("out")).unwrap().count(), 0);
    }

    #[test]
    fn a_copy_of_a_step_is_a_new_record() {
        let task = |id: &str| format!("<task id=\"{id}\" name=\"a\" mif:record=\"urn:mif:R\"/>");
        let (folder, report) = taken("copy", &(task("A") + &task("B")));
        assert_eq!(
            elements(&report, "read_otherwise", "as a copy does"),
            serde_json::json!(["B"])
        );
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(read("a.md").contains("\nid: \"R\"\n"));
        assert!(!read("b.md").contains("\nid: \"R\"\n"));
    }

    #[test]
    fn a_name_never_leads_out_of_the_folder_or_onto_another_file() {
        let steps = r#"<task id="A" name="a" mif:entity="../../out"/><task id="b" name="b"/><task id="B" name="c"/><task id="index" name="d"/>"#;
        let (folder, _) = taken("names", steps);
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        let expected = [
            "_.._.._out.md",
            "b.md",
            "b_2.md",
            "file.md",
            "index_2.md",
            "p.md",
        ];
        assert_eq!(files, expected);
    }

    #[test]
    fn what_the_records_have_no_place_for_is_named() {
        let steps = r#"
            <startEvent id="S" name="s"><conditionalEventDefinition id="C"><condition>It rains</condition></conditionalEventDefinition></startEvent>
            <task id="T" name="t" startQuantity="1" completionQuantity="2" default="F2"><multiInstanceLoopCharacteristics id="M"/></task>
            <complexGateway id="G" name="g"/><callActivity id="L" name="l" calledElement="elsewhere"/>
            <boundaryEvent id="X" name="x" attachedToRef="nothing"><errorEventDefinition id="E"/></boundaryEvent>
            <endEvent id="Z" name="z"/>
            <sequenceFlow id="F1" name="now" sourceRef="S" targetRef="T"/><sequenceFlow id="F2" sourceRef="T" targetRef="G"/>
            <sequenceFlow id="F3" sourceRef="T" targetRef="L"/><sequenceFlow id="F4" sourceRef="X" targetRef="Z"/>
            <sequenceFlow id="F5" sourceRef="G" targetRef="gone"/>"#;
        let (_, report) = taken("rest", steps);
        let left = [
            ("The condition of an event", "S"),
            ("type multiInstanceLoopCharacteristics", "M"),
            ("attribute `completionQuantity` of a task", "T"),
            ("attribute `default` of a task", "T"),
            ("call of a process that is not in the file", "L"),
            ("border of something not in the file", "X"),
            ("does not leave a split", "F1"),
            ("no activity", "F4"),
            ("something that is no step", "F5"),
        ];
        for (what, id) in left {
            assert_eq!(
                elements(&report, "left_out", what),
                serde_json::json!([id]),
                "{what}"
            );
        }
        let otherwise = [
            ("complex gateway", "G"),
            ("neither splits nor joins", "G"),
            ("without a gateway", "T"),
            ("not one that the records know", "X"),
        ];
        for (what, id) in otherwise {
            assert_eq!(
                elements(&report, "read_otherwise", what),
                serde_json::json!([id]),
                "{what}"
            );
        }
        assert!(
            !report.to_string().contains("startQuantity"),
            "the usual value says nothing"
        );
    }
}
