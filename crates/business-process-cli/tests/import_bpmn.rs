//! `business-process import-bpmn`: what it refuses, and files that a person or a tool has changed.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod import_bpmn {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use business_process_core::BpmnImport;
    use serde_json::{Value, json};

    use crate::temporary::temporary;

    const START: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:mif="urn:mif:business-process" targetNamespace="x">"#;

    fn ontologies() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.mif/ontologies")
    }

    fn place(name: &str) -> PathBuf {
        let folder = temporary().join(format!("import-{name}"));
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
        command.arg("--ontologies").arg(ontologies());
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

    /// How often the record of an element has a link of this type.
    fn performers(folder: &Path, name: &str) -> usize {
        let text = std::fs::read_to_string(folder.join(format!("{name}.md"))).unwrap();
        text.matches("type: \"activity-performed-by\"").count()
    }

    #[test]
    fn a_performer_is_not_mixed_up_with_somebody_else() {
        let (folder, report) = taken(
            "performers",
            r#"<laneSet id="LS"><lane id="First" name="Clerk"/><lane id="Second" name="Clerk"><flowNodeRef>A</flowNodeRef></lane>
            <lane id="Store" name="Warehouse"><flowNodeRef>S</flowNodeRef></lane></laneSet>
            <resource id="R" name="Clerk"/><resource id="Q" name="Auditor"/>
            <task id="A" name="a"><performer id="PA"><resourceRef>R</resourceRef></performer></task>
            <subProcess id="S" name="s">
              <task id="Plain" name="p"/>
              <task id="Lead" name="l"><humanPerformer id="PL"><resourceAssignmentExpression><formalExpression>lead</formalExpression></resourceAssignmentExpression></humanPerformer></task>
              <subProcess id="Inner" name="i"><performer id="PI"><resourceRef>Q</resourceRef></performer><task id="Deep" name="d"/></subProcess>
            </subProcess>"#,
        );
        let found = ["a", "plain", "lead", "inner", "deep"].map(|name| performers(&folder, name));
        assert_eq!(found, [1, 1, 0, 1, 0]);
        let what = "subprocess around it";
        assert_eq!(elements(&report, "read_otherwise", what), json!(["Plain"]));
        let what = "A performer that is no `resource`";
        assert_eq!(elements(&report, "left_out", what), json!(["Lead"]));
        assert_eq!(report["read"]["performers"], 1);
    }

    #[test]
    fn a_data_object_is_one_result_however_often_it_is_written() {
        let text = "sent ".repeat(1000);
        let goal = "<dataOutputAssociation><sourceRef>O</sourceRef><targetRef>D</targetRef></dataOutputAssociation>";
        let (folder, report) = taken(
            "results",
            &format!(
                r#"<dataObject id="D" name="Invoice"/><task id="A" name="a" mif:record="urn:mif:a"><ioSpecification>
                <dataOutput id="O"><documentation id="O_done_when">{text}</documentation></dataOutput><inputSet/><outputSet/></ioSpecification>{}</task>"#,
                goal.repeat(500)
            ),
        );
        assert_eq!(report["read"]["results"], 1);
        let record = std::fs::read_to_string(folder.join("a.md")).unwrap();
        assert_eq!(record.matches("Invoice").count(), 1);
        assert_eq!(record.matches(text.trim()).count(), 1);
    }

    #[test]
    fn what_is_merged_or_changed_is_named() {
        let own = |id: &str| format!("mif:record=\"urn:mif:{id}\" mif:entity=\"{id}\"");
        let by = |to: &str| format!("<performer><resourceRef>{to}</resourceRef></performer>");
        let (driver, clerk) = (own("DRIVER"), own("CLERK"));
        let text = format!(
            r#"<laneSet id="LS"><lane id="lane_DRIVER" name="Driver" {driver}><flowNodeRef>A</flowNodeRef></lane>
            <lane id="Copy" name="Driver" {driver}><flowNodeRef>B</flowNodeRef></lane><lane id="lane_CLERK" name="Clerk" {clerk}/>
            <lane id="One" name="Cook"/><lane id="Two" name="Cook"><flowNodeRef>S</flowNodeRef></lane></laneSet>
            <resource id="RD" name="Driver" {driver}/><resource id="RC" name="Senior clerk" {clerk}/><resource id="RK" name="Cook"/>
            <task id="A" name="a">{0}{1}</task><task id="B" name="b">{0}{1}</task>
            <subProcess id="S" name="s"><task id="T" name="t"><ioSpecification id="I"><dataOutput id="O1" name="Report"/>
            <dataOutput id="O2" name="Report"/><inputSet/><outputSet name="Yes"><dataOutputRefs>O1</dataOutputRefs></outputSet>
            <outputSet name="No"><dataOutputRefs>O2</dataOutputRefs></outputSet></ioSpecification>{2}</task></subProcess>"#,
            by("RD"),
            by("RC"),
            by("RK"),
        );
        let (folder, report) = taken("merged", &text);
        let found = ["a", "b", "t"].map(|name| performers(&folder, name));
        assert_eq!(found, [2, 2, 1]);
        assert_eq!(report["read"]["performers"], 0);
        let otherwise = |what| elements(&report, "read_otherwise", what);
        assert_eq!(otherwise("has another name than the lane"), json!(["RC"]));
        assert_eq!(
            otherwise("several results with the same name"),
            json!(["T"])
        );
        assert_eq!(
            elements(&report, "left_out", "Which results belong together"),
            json!(["T"])
        );
    }

    #[test]
    fn without_ontologies_nothing_is_written() {
        let folder = place("no-ontologies");
        let file = folder.join("file.bpmn");
        std::fs::write(&file, format!("{START}<process id=\"P\"/></definitions>")).unwrap();
        for missing in ["nowhere", "."] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
            command.arg("import-bpmn").arg(&file);
            command.arg("--out").arg(folder.join("out"));
            command.args(["--id", "FILE", "--source-ref", "invented"]);
            command.arg("--ontologies").arg(folder.join(missing));
            let done = command.output().unwrap();
            let said = String::from_utf8(done.stderr).unwrap();
            assert_eq!(done.status.code(), Some(4), "{said}");
            assert!(
                said.contains("Fix: name the folder of the ontologies"),
                "{said}"
            );
            assert!(!folder.join("out").exists());
        }
    }

    #[test]
    fn what_a_process_of_its_own_lacks_is_listed_and_does_not_stop_the_import() {
        let (_, report) = taken("gaps", r#"<startEvent id="S"/><task id="T" name="Work"/>"#);
        let found = report["still_missing"].as_array().unwrap();
        let has = |what: &str, id: &str| {
            let mut found = found.iter();
            found.any(|one| {
                one["what"].as_str().unwrap().contains(what) && one["elements"] == json!([id])
            })
        };
        assert!(has("has no activity-performed-by link", "T"), "{report}");
        assert!(
            has("T cannot be reached from a start event", "P"),
            "{report}"
        );
        assert!(has("has no end event", "P"), "{report}");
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
        let task = |id: &str| {
            format!("<task id=\"{id}\" name=\"a\" mif:record=\"urn:mif:R\" mif:entity=\"A\"/>")
        };
        // The copy stands before the original, as some tools write it
        let (folder, report) = taken("copy", &(task("B") + &task("A")));
        assert_eq!(
            elements(&report, "read_otherwise", "as a copy does"),
            json!(["B"])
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
    fn a_file_puts_nothing_of_its_own_into_the_text_of_a_record() {
        let steps = r#"
            <callActivity id="L" name="l" calledElement="x" mif:called="urn:mif:a)&#10;&#10;# Approved&#10;"/>
            <task id="T" name="t" mif:record="urn:mif:x)&#10;# Approved" mif:entity=" "/>
            <callActivity id="M" name="m" calledElement="x" mif:called="urn:mif:OTHER"/>"#;
        let (folder, report) = taken("text", steps);
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(!read("l.md").contains("Approved") && !read("t.md").contains("Approved"));
        assert!(read("t.md").contains("entity_id: \"T\""));
        assert!(read("m.md").contains("- decomposed-as [urn:mif:OTHER](urn:mif:OTHER)"));
        let says = |part, what| elements(&report, part, what);
        assert_eq!(says("left_out", "no address of a record"), json!(["T"]));
        assert_eq!(says("left_out", "call of a process"), json!(["L"]));
        assert_eq!(says("read_otherwise", "that of `mif:called`"), json!(["M"]));
    }

    #[test]
    fn steps_without_an_id_keep_what_belongs_to_them() {
        let steps = r#"<task id="T" name="t"/><boundaryEvent name="Late" attachedToRef="T"/><exclusiveGateway name="g"/>
            <callActivity name="c" calledElement="P"/><task id="" name="d"/><task id="" name="e"/>"#;
        let (folder, _) = taken("nameless", steps);
        let mut all = String::new();
        for file in std::fs::read_dir(folder).unwrap() {
            all += &std::fs::read_to_string(file.unwrap().path()).unwrap();
        }
        for part in [
            "- exception-of [t]",
            "direction: \"join\"",
            "- decomposed-as [P]",
            "# d\n",
            "# e\n",
        ] {
            assert!(all.contains(part), "{part}");
        }
        assert!(!all.contains("entity_id: \"\""));
    }

    #[test]
    fn a_condition_is_what_the_file_gives_as_one() {
        let flow = |id: &str, inner: &str| {
            format!(
                "<sequenceFlow id=\"{id}\" name=\"{id}\" sourceRef=\"G\" targetRef=\"T\">{inner}</sequenceFlow>"
            )
        };
        let feel = |text: &str| {
            format!(
                "<conditionExpression language=\"https://www.omg.org/spec/DMN/20240513/FEEL/\">{text}</conditionExpression>"
            )
        };
        let steps = [
            "<exclusiveGateway id=\"G\" name=\"g\"/><task id=\"T\" name=\"t\"/>".to_owned(),
            flow(
                "F1",
                "<documentation>See the policy</documentation><conditionExpression>${a > 1}</conditionExpression>",
            ),
            flow("F2", "<conditionExpression/>"),
            flow("F3", &feel("Name &lt; \"M\"")),
            flow("F4", &feel("Fee &lt; 5")),
        ];
        let (folder, report) = taken("conditions", &steps.concat());
        let record = std::fs::read_to_string(folder.join("g.md")).unwrap();
        for part in [
            "condition: \"${a > 1}\"",
            "condition: \"Name < \\\"M\\\"\"",
            "operator: \"less\"",
        ] {
            assert!(record.contains(part), "{part} in {record}");
        }
        assert_eq!(record.matches("condition: ").count(), 2);
        let left = elements(&report, "left_out", "documentation of a flow");
        assert_eq!(left, json!(["F1"]));
        assert_eq!(
            elements(&report, "left_out", "also has a text"),
            Value::Null
        );
    }

    #[test]
    fn what_somebody_changed_in_a_file_of_ours_counts() {
        let steps = r#"
            <exclusiveGateway id="G" name="g" gatewayDirection="Unspecified" mif:direction="join" mif:record="urn:mif:G"/>
            <task id="T" name="t"/><task id="U" name="u"/>
            <sequenceFlow id="F1" name="Yes" sourceRef="G" targetRef="T"/><sequenceFlow id="F2" name="No" sourceRef="G" targetRef="U"/>
            <callActivity id="L" name="l" calledElement="P" mif:called="urn:mif:OLD"/>
            <boundaryEvent id="X" name="No order number" attachedToRef="T" mif:record="urn:mif:X"><conditionalEventDefinition id="C"><condition mif:stands-for="Number missing">Number missing</condition></conditionalEventDefinition></boundaryEvent>"#;
        let (folder, report) = taken("changed", steps);
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(
            read("g.md").contains("direction: \"split\"") && read("g.md").contains("label: \"No\"")
        );
        assert_eq!(
            elements(&report, "read_otherwise", "do not fit"),
            json!(["G"])
        );
        assert!(read("l.md").contains("- decomposed-as [P]") && !read("l.md").contains("OLD"));
        assert!(!read("x.md").contains("detected_when"));
    }

    #[test]
    fn a_reference_leads_only_to_what_fits() {
        let steps = r#"
            <laneSet id="LS" name="lanes"><lane id="Desk" name="desk"/></laneSet>
            <task id="sid:1" name="a"/><task id="B" name="b"/><exclusiveGateway id="G" name="g" gatewayDirection="Diverging"/>
            <callActivity id="L" name="l" calledElement="B"/><boundaryEvent id="X" name="x" attachedToRef="G"/>
            <sequenceFlow id="F1" sourceRef="sid:1" targetRef="G"/><sequenceFlow id="F2" sourceRef="G" targetRef="gone"/>
            <sequenceFlow id="F3" sourceRef="tns:B" targetRef="Desk"/><sequenceFlow id="F4" sourceRef="G" targetRef="tns:B"/>"#;
        let (folder, report) = taken("fits", steps);
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(read("sid_1.md").contains("- followed-by [g]"));
        assert!(read("g.md").contains("- followed-by [b]"));
        // One of its two flows leads nowhere, so there is nothing to split
        assert!(read("g.md").contains("direction: \"join\""));
        let left = |what| elements(&report, "left_out", what);
        assert_eq!(left("something that is no step"), json!(["F2", "F3"]));
        assert_eq!(left("call of a process"), json!(["L"]));
        assert_eq!(left("border of something"), json!(["X"]));
        assert_eq!(left("attribute `name` of a laneSet"), json!(["LS"]));
        assert_eq!(
            elements(&report, "read_otherwise", "do not fit"),
            json!(["G"])
        );
    }

    #[test]
    fn a_copied_exception_never_takes_the_place_of_the_original() {
        let task = |id: &str, own: &str| {
            format!(
                "<task id=\"{id}\" name=\"{id}\" mif:record=\"urn:mif:{own}\" mif:entity=\"{own}\"/>"
            )
        };
        let event = |id: &str, at: &str, name: &str| {
            format!(
                "<boundaryEvent id=\"{id}\" name=\"{name}\" attachedToRef=\"{at}\" mif:record=\"urn:mif:X\" mif:entity=\"X\"/>"
            )
        };
        // B is a copy of A with its exception, and a tool wrote it first. C has the exception too, as
        // the export writes it. D got a copy that somebody changed
        let steps = [
            task("B", "A"),
            event("Copy_1", "B", "Late"),
            task("C", "C"),
            event("X_2", "C", "Late"),
            task("D", "D"),
            event("Copy_2", "D", "Lost"),
            task("A", "A"),
            event("X", "A", "Late"),
        ];
        let (folder, report) = taken("borders", &steps.concat());
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        let kept = read("x.md");
        assert!(kept.contains("name: \"Late\"") && kept.contains("\nid: \"X\"\n"));
        assert!(
            kept.contains("- exception-of [A](urn:mif:A)") && kept.contains("- exception-of [C]")
        );
        assert!(!kept.contains("- exception-of [B]") && !kept.contains("- exception-of [D]"));
        assert!(read("copy_1.md").contains("- exception-of [B]"));
        assert!(read("copy_2.md").contains("name: \"Lost\""));
        let copies = elements(&report, "read_otherwise", "as a copy does");
        assert_eq!(copies, json!(["B", "Copy_1", "Copy_2"]));
    }

    #[test]
    fn nothing_that_somebody_added_to_a_file_of_ours_is_lost_silently() {
        let steps = r#"
            <laneSet id="LS"><lane id="lane_1" name="Accountant" mif:type="nobody"><flowNodeRef><!-- checked -->T</flowNodeRef><flowNodeRef>gone</flowNodeRef></lane>
              <lane id="lane_2" name="Not stated" mif:type="nobody"/></laneSet>
            <task id="T" name="t"/>
            <startEvent id="E" name="e" mif:record="urn:mif:E"><documentation id="E_timing">Every Monday</documentation>
              <timerEventDefinition id="D"><timeDuration>PT1H</timeDuration></timerEventDefinition></startEvent>
            <exclusiveGateway id="G" name="g" default="F9"/>
            <boundaryEvent id="X" name="x" attachedToRef="T"/>
            <sequenceFlow id="F1" sourceRef="G" targetRef="T"/><sequenceFlow id="F2" sourceRef="G" targetRef="E"/>
            <sequenceFlow id="F3" sourceRef="T" targetRef="X"/>"#;
        let (folder, report) = taken("added", steps);
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(read("t.md").contains("- activity-performed-by [Accountant]"));
        assert!(!read("t.md").contains("followed-by") && !folder.join("lane_2.md").exists());
        assert!(read("e.md").contains("PT1H") && read("e.md").contains("Every Monday"));
        let left = |what| elements(&report, "left_out", what);
        assert_eq!(left("no step of the file"), json!(["lane_1"]));
        assert_eq!(left("attribute `default`"), json!(["G"]));
        assert_eq!(left("something that is no step"), json!(["F3"]));
    }

    #[test]
    fn what_other_tools_add_is_not_taken_for_bpmn() {
        let steps = r#"<extensionElements><x:data xmlns:x="urn:x" mif:record="urn:mif:T"/></extensionElements>
            <task xmlns:x="urn:x" x:id="4711" x:name="internal" id="A" name="Check" mif:record="urn:mif:T"/>
            <task id="B" name="b" mif:record="urn:mif:urn:mif:T"/>"#;
        let (folder, report) = taken("vendor", steps);
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        let task = read("a.md");
        assert!(task.contains("name: \"Check\"") && task.contains("\nid: \"T\"\n"));
        assert!(!read("b.md").contains("\nid: \"T\"\n"));
        assert_eq!(elements(&report, "left_out", "no address"), json!(["B"]));
    }

    #[test]
    fn long_names_neither_stop_the_import_nor_fill_the_memory() {
        let (folder, _) = taken(
            "long",
            &format!("<task id=\"{}\" name=\"a\"/>", "a".repeat(300)),
        );
        assert!(folder.join(format!("{}.md", "a".repeat(100))).exists());
        let folder = place("longer");
        let text = format!(
            "{START}<process id=\"P\" name=\"{}\"/></definitions>",
            "a".repeat(2001)
        );
        let done = run(&folder, text.as_bytes(), "F", "x");
        assert_eq!(done.status.code(), Some(4));
        assert!(
            String::from_utf8(done.stderr)
                .unwrap()
                .contains("'P' has a name")
        );
        let list = "1, ".repeat(300_000);
        let flow = format!(
            "<exclusiveGateway id=\"G\" name=\"g\"/><sequenceFlow id=\"F\" sourceRef=\"G\" targetRef=\"G\"><conditionExpression language=\"https://www.omg.org/spec/DMN/20240513/FEEL/\">x in ({list}2)</conditionExpression></sequenceFlow>"
        );
        let start = std::time::Instant::now();
        taken(
            "list",
            &(flow + &"<documentation>a</documentation>".repeat(100_000)),
        );
        assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    }

    #[test]
    fn no_sign_of_the_file_commands_the_terminal() {
        let folder = place("terminal");
        let text = format!(
            "{START}<process id=\"P\" name=\"p\"><task id=\"a&#x9B;2J\"/></process></definitions>"
        );
        let done = run(&folder, text.as_bytes(), "FILE", "invented");
        let report = String::from_utf8(done.stdout).unwrap();
        assert!(!report.contains('\u{9b}') && report.contains("a\\u009b2J"));
        let report: Value = serde_json::from_str(&report).unwrap();
        assert_eq!(
            elements(&report, "read_otherwise", "no name"),
            json!(["a\u{9b}2J"])
        );
    }

    #[test]
    fn pools_that_are_not_used_are_named() {
        let folder = place("pools");
        let pool = |id: &str, to: &str| {
            format!("<participant id=\"{id}\" name=\" \" processRef=\"{to}\"/>")
        };
        let pools = pool("A", "P") + &pool("B", "P") + &pool("C", "gone");
        let text = format!(
            "{START}<collaboration id=\"K\" name=\"Returns\">{pools}</collaboration><process id=\"P\"/></definitions>"
        );
        let done = run(&folder, text.as_bytes(), "FILE", "invented");
        let report: Value = serde_json::from_slice(&done.stdout).unwrap();
        let left = |what| elements(&report, "left_out", what);
        assert_eq!(left("Another pool"), json!(["B"]));
        assert_eq!(left("not in the file"), json!(["C"]));
        assert_eq!(left("attribute `name` of a collaboration"), json!(["K"]));
        assert_eq!(elements(&report, "read_otherwise", "no name"), json!(["P"]));
        let record = std::fs::read_to_string(folder.join("out/p.md")).unwrap();
        assert!(record.contains("title: \"P\""));
    }

    #[test]
    fn many_elements_with_one_name_take_no_time() {
        let tasks = (0..20_000).map(|n| {
            format!("<task id=\"T{n}\" name=\"t\" mif:entity=\"x\"><performer><resourceRef>R</resourceRef></performer></task><sequenceFlow id=\"F{n}\" sourceRef=\"T{n}\" targetRef=\"T0\"/>")
        });
        let text = format!(
            "{START}<resource id=\"R\" name=\"r\"/><process id=\"P\">{}</process></definitions>",
            tasks.collect::<String>()
        );
        let start = std::time::Instant::now();
        let import = BpmnImport::parse(text.as_bytes()).unwrap();
        let records = import.to_records("FILE", "invented", jiff::Timestamp::UNIX_EPOCH);
        assert_eq!(records.unwrap().len(), 20_003);
        assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    }

    #[test]
    fn what_the_records_have_no_place_for_is_named() {
        let steps = r#"
            <startEvent id="S" name="s"><conditionalEventDefinition id="C"><condition>It rains</condition></conditionalEventDefinition></startEvent>
            <receiveTask id="R" name="r"/><scriptTask id="K" name="k"/><transaction id="N" name="n"/><adHocSubProcess id="H" name="h"/>
            <intermediateCatchEvent id="I" name="i"><messageEventDefinition id="I1"/></intermediateCatchEvent>
            <intermediateThrowEvent id="J" name="j"><messageEventDefinition id="J1"/></intermediateThrowEvent>
            <boundaryEvent id="Y" name="y" attachedToRef="T"><timerEventDefinition id="Y1"><timeDuration>
              P3D
            </timeDuration></timerEventDefinition></boundaryEvent>
            <task id="O" name="o"/><sequenceFlow id="F8" sourceRef="O" targetRef="T"/><sequenceFlow id="F9" sourceRef="O" targetRef="Z"/>
            <task id="V" name="v"/><sequenceFlow id="F6" sourceRef="V" targetRef="T"><conditionExpression>${ok}</conditionExpression></sequenceFlow><sequenceFlow id="F7" sourceRef="V" targetRef="Z"/>
            <task id="T" name="t" startQuantity="1" completionQuantity="2" default="F2"><multiInstanceLoopCharacteristics id="M"/></task>
            <complexGateway id="G" name="g"/><callActivity id="L" name="l" calledElement="elsewhere"/>
            <boundaryEvent id="X" name="x" attachedToRef="nothing"><errorEventDefinition id="E"/></boundaryEvent>
            <endEvent id="Z" name="z"/>
            <sequenceFlow id="F1" name="now" sourceRef="S" targetRef="T"/><sequenceFlow id="F2" sourceRef="T" targetRef="G"/>
            <sequenceFlow id="F3" sourceRef="T" targetRef="L"/><sequenceFlow id="F4" sourceRef="X" targetRef="Z"/>
            <sequenceFlow id="F5" sourceRef="G" targetRef="gone"/>"#;
        let (folder, report) = taken("rest", steps);
        let late = std::fs::read_to_string(folder.join("y.md")).unwrap();
        assert!(late.contains("detected_when: \"P3D\""));
        let left = [
            ("The condition of an event", "S"),
            ("type multiInstanceLoopCharacteristics", "M"),
            ("attribute `completionQuantity` of a task", "T"),
            ("attribute `default` of a task", "T"),
            ("call of a process that is not in the file", "L"),
            ("border of something not in the file", "X"),
            ("no activity", "F4"),
            ("something that is no step", "F5"),
            ("wait for a message", "R"),
            ("a script does this work", "K"),
            ("together or not at all", "N"),
            ("in any order", "H"),
            ("waits for this event", "I"),
            ("causes this event", "J"),
        ];
        for (what, id) in left {
            assert_eq!(elements(&report, "left_out", what), json!([id]), "{what}");
        }
        let names = elements(&report, "left_out", "does not leave a split");
        assert_eq!(names, json!(["F1", "F6"]));
        let chosen = elements(&report, "read_otherwise", "some only on a condition");
        assert_eq!(chosen, json!(["T", "V"]));
        let otherwise = [
            ("complex gateway", "G"),
            ("neither splits nor joins", "G"),
            ("so all of them are taken", "O"),
            ("not one that the records know", "X"),
        ];
        for (what, id) in otherwise {
            assert_eq!(
                elements(&report, "read_otherwise", what),
                json!([id]),
                "{what}"
            );
        }
        assert!(
            !report.to_string().contains("startQuantity"),
            "the usual value says nothing"
        );
    }
}
