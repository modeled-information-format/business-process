//! `business-process import-log` as a person runs it. The counts that were made by hand are held
//! to the command in `tests/test_log_import.py`.

#[cfg(test)]
mod import_log {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PROCESS: &str = "---\nid: p\nentity: {entity_type: process-definition, entity_id: P, name: Repair}\nrelationships:\n- {type: has-element, target: urn:mif:a}\n- {type: has-element, target: urn:mif:b}\n- {type: has-element, target: urn:mif:d}\n- {type: has-element, target: urn:mif:j}\n---\n";
    const CHECK: &str = "---\nid: a\nentity: {entity_type: process-activity, entity_id: A, name: Weigh, work_outputs: [{label: Weight}, {label: Color}]}\nrelationships: [{type: followed-by, target: urn:mif:d}]\n---\n";
    const REPAIR: &str =
        "---\nid: b\nentity: {entity_type: process-activity, entity_id: B, name: Repair it}\n---\n";
    const JOIN: &str = "---\nid: j\nentity: {entity_type: decision-point, entity_id: J, gateway_kind: exclusive, direction: join}\n---\n";

    fn split(outcomes: &str) -> String {
        format!(
            "---\nid: d\nentity: {{entity_type: decision-point, entity_id: D, gateway_kind: exclusive, direction: split, outcomes: [{outcomes}]}}\n---\n"
        )
    }

    struct Case(PathBuf);

    impl Case {
        fn new(name: &str, outcomes: &str) -> Self {
            let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("import-log-{name}"));
            if folder.exists() {
                std::fs::remove_dir_all(&folder).unwrap();
            }
            std::fs::create_dir_all(folder.join("records")).unwrap();
            let case = Self(folder);
            let split = split(outcomes);
            for (file, text) in [
                ("p", PROCESS),
                ("a", CHECK),
                ("b", REPAIR),
                ("d", &split),
                ("j", JOIN),
            ] {
                case.write(&format!("records/{file}.md"), text);
            }
            case
        }

        fn write(&self, name: &str, content: impl AsRef<[u8]>) {
            std::fs::write(self.0.join(name), content).unwrap();
        }

        fn run(&self, options: &[&str]) -> (Option<i32>, String, String) {
            let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
                .current_dir(&self.0)
                .args(["import-log", "log", "--records", "records"])
                .args(options)
                .output()
                .unwrap();
            let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
            (done.status.code(), text(&done.stdout), text(&done.stderr))
        }

        /// What the command says about a log that it cannot count.
        fn refused(&self, log: impl AsRef<[u8]>, options: &[&str]) -> String {
            self.write("log", log);
            let (code, out, err) = self.run(options);
            assert_eq!((code, out.as_str()), (Some(4), ""), "{err}");
            assert!(
                err.starts_with("Error: ") && err.contains("\n  Fix: "),
                "{err}"
            );
            err
        }
    }

    /// A log where item number n was weighed once, with each value in turn.
    fn weighed(values: &[&str]) -> String {
        let event = |(place, value): (usize, &&str)| {
            format!(
                r#"{{"id":"e{place}","type":"Weigh","time":"2026-01-01T00:00:00Z","attributes":[{{"name":"w","value":{value}}}],"relationships":[{{"objectId":"x","qualifier":""}}]}}"#
            )
        };
        let events: Vec<String> = values.iter().enumerate().map(event).collect();
        format!(
            r#"{{"objects":[{{"id":"x","type":"item"}}],"events":[{}]}}"#,
            events.join(",")
        )
    }

    fn shares(name: &str, outcomes: &str, values: &[&str]) -> String {
        let case = Case::new(name, outcomes);
        case.write("log", weighed(values));
        let (_, out, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!(err, "");
        let start = out.find("\"outcome_shares\"").unwrap();
        let end = out.find("\"unmatched_activities\"").unwrap();
        out[start..end].split_whitespace().collect()
    }

    const TWO: &str = "{label: Yes}, {label: No}";

    #[test]
    fn content_that_is_no_readable_log_is_refused() {
        let case = Case::new("broken", TWO);
        let sqlite = "SQLite format 3\0";
        let ocel_xml = "<log><object-types/><events/></log>";
        let good = weighed(&["1"]);
        for (log, expected) in [
            ("", "neither JSON nor XML"),
            ("case,activity\n1,Weigh\n", "neither JSON nor XML"),
            (&good[..40], "not valid JSON"),
            ("[]", "no event log"),
            ("{\"events\": []}", "no event log"),
            ("{\"ocel:events\": {}}", "OCEL 1.0"),
            (
                "{\"events\": [], \"objects\": []}",
                "no event belongs to a case",
            ),
            (sqlite, "SQLite"),
            ("<log><trace>", "not valid XML"),
            ("<html/>", "root element is not 'log'"),
            ("<log/>", "no event belongs to a case"),
            (ocel_xml, "OCEL 2.0 as XML"),
            ("PK\u{3}\u{4}", "compressed"),
            (
                "<!DOCTYPE log SYSTEM 'x.dtd'><log/>",
                "Fix: remove the DOCTYPE line",
            ),
        ] {
            let err = case.refused(log, &[]);
            assert!(err.contains(expected), "{log}: {err}");
        }
        assert!(case.refused([0x1f, 0x8b, 8], &[]).contains("compressed"));
        assert!(case.refused([0xff, 0xfe], &[]).contains("not UTF-8"));
        std::fs::remove_file(case.0.join("log")).unwrap();
        let (code, _, err) = case.run(&[]);
        assert_eq!(code, Some(4));
        assert!(err.contains("cannot read 'log'"), "{err}");
    }

    #[test]
    fn an_event_or_object_without_its_parts_or_with_a_used_id_is_refused() {
        let case = Case::new("parts", TWO);
        for (events, objects, expected) in [
            (r#"{"type":"T"}"#, "", "event number 1 has no id"),
            (r#"{"id":"e"}"#, "", "event number 1 has no type"),
            (r#"{"id":"e","type":" "}"#, "", "event number 1 has no type"),
            ("", r#"{"id":"x"}"#, "object number 1 has no type"),
            (
                r#"{"id":"e","type":"T"},{"id":"e","type":"U"}"#,
                "",
                "two events have the id 'e'",
            ),
            (
                "",
                r#"{"id":"x","type":"T"},{"id":"x","type":"U"}"#,
                "two objects have the id 'x'",
            ),
            (
                "",
                r#"{"id":"\u001b[2J","type":"T"},{"id":"\u001b[2J","type":"U"}"#,
                "two objects have the id ' [2J'",
            ),
        ] {
            let log = format!(r#"{{"events":[{events}],"objects":[{objects}]}}"#);
            let err = case.refused(log, &[]);
            assert!(err.contains(expected), "{err}");
        }
    }

    #[test]
    fn the_type_of_a_case_has_to_be_clear() {
        let case = Case::new("case-type", TWO);
        let two = r#"{"objects":[{"id":"x","type":"item"},{"id":"y","type":"order"}],"events":[{"id":"e","type":"T","relationships":[{"objectId":"x"},{"objectId":"y"}]}]}"#;
        for options in [&[][..], &["--case-type", "Item"]] {
            let err = case.refused(two, options);
            assert!(err.contains("the events refer to: item, order"), "{err}");
        }
        let xes = "<log><trace><event><string key='concept:name' value='T'/></event></trace></log>";
        let err = case.refused(xes, &["--case-type", "item"]);
        assert!(err.contains("each trace is a case"), "{err}");
    }

    #[test]
    fn a_question_about_something_that_is_not_there_is_refused() {
        let case = Case::new("question", TWO);
        let log = weighed(&["\"yes\""]);
        for (options, expected) in [
            (&["--process", "Q"][..], "the records hold: P"),
            (&["--decision", "Q", "w"], "no such decision point"),
            (&["--decision", "A", "w"], "no such decision point"),
            (&["--decision", "J", "w"], "not an exclusive split"),
            (&["--without", "Weigh", "Repair"], "an activity 'Repair'"),
        ] {
            let err = case.refused(&log, options);
            assert!(err.contains(expected), "{err}");
        }
        case.write("records/a.md", CHECK.replace("followed-by", "part-of"));
        let err = case.refused(&log, &["--decision", "D", "w"]);
        assert!(err.contains("no activity of the process shows"), "{err}");
        let test = |input| {
            format!("{{label: {input}, test: {{input: {input}, operator: equal, value: 1}}}}")
        };
        let outcomes = [test("Weight"), test("Color")].join(", ");
        case.write("records/d.md", split(&outcomes));
        let err = case.refused(&log, &["--decision", "D", "w"]);
        assert!(err.contains("more than one input"), "{err}");
        case.write(
            "records/p2.md",
            PROCESS.replace("id: p", "id: p2").replace("P,", "P2,"),
        );
        let err = case.refused(&log, &[]);
        assert!(err.contains("the records hold: P, P2"), "{err}");
        for file in ["p", "p2"] {
            std::fs::remove_file(case.0.join(format!("records/{file}.md"))).unwrap();
        }
        let err = case.refused(&log, &[]);
        assert!(err.contains("no process definition"), "{err}");
    }

    #[test]
    fn a_decision_that_is_named_twice_is_refused() {
        let case = Case::new("twice", TWO);
        let options = ["--decision", "D", "w", "--decision", "D", "v"];
        let err = case.refused(weighed(&["1"]), &options);
        assert!(err.contains("it is named twice"), "{err}");
    }

    /// Weigh leads to the split, and `more` says what else the flow has. B gives the weight too.
    fn two_weights(name: &str, process: &str, from_check: &str, from_repair: &str) -> Case {
        let test = |label: &str, operator: &str| {
            format!("{{label: {label}, test: {{input: Weight, operator: {operator}, value: 5}}}}")
        };
        let case = Case::new(
            name,
            &[test("Low", "less"), test("High", "greater")].join(", "),
        );
        let repair = "name: Repair it, work_outputs: [{label: Weight}]";
        let links = format!("}}\nrelationships: [{from_repair}]\n");
        let repair = REPAIR
            .replace("name: Repair it", repair)
            .replace("}\n", &links);
        case.write("records/b.md", repair);
        let check = CHECK.replace("{type: followed-by, target: urn:mif:d}", from_check);
        case.write("records/a.md", check);
        case.write("records/p.md", PROCESS.replace("name: Repair", process));
        let log = weighed(&["1", "9"]).replacen(
            "\"e1\",\"type\":\"Weigh\"",
            "\"e1\",\"type\":\"Repair it\"",
            1,
        );
        case.write("log", log);
        case
    }

    #[test]
    fn only_the_value_that_the_split_is_reached_with_counts() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let (split, repair) = (to("d"), to("b"));
        for (name, from_check, from_repair, expected) in [
            ("after", &split, "", "\"Low\": [1, 1], \"High\": [0, 1]"),
            (
                "replaced",
                &repair,
                &split[..],
                "\"Low\": [0, 1], \"High\": [1, 1]",
            ),
            (
                "either",
                &split,
                &split,
                "\"Low\": [1, 2], \"High\": [1, 2]",
            ),
        ] {
            let case = two_weights(name, "name: Repair", from_check, from_repair);
            let (_, out, err) = case.run(&["--decision", "D", "w"]);
            assert_eq!(err, "");
            let out: String = out.split_whitespace().collect();
            let expected: String = expected.split_whitespace().collect();
            assert!(
                out.contains(&format!("\"D\":{{{expected}}}")),
                "{name}: {out}"
            );
        }
        let case = two_weights("mixed", "name: Repair, flow_style: mixed", &split, &split);
        let (code, _, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!(code, Some(4));
        assert!(err.contains("in no stated order"), "{err}");
    }

    #[test]
    fn a_value_that_may_be_given_again_before_the_split_is_named() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let split = to("d");
        let both = format!("{split}, {}", to("b"));
        for (name, from_check, from_split, expected) in [
            ("again", &both, String::new(), true),
            ("loop", &split, to("b"), false),
        ] {
            let case = two_weights(name, "name: Repair", from_check, &split);
            let record = std::fs::read_to_string(case.0.join("records/d.md")).unwrap();
            let links = format!("}}\nrelationships: [{from_split}]\n---\n");
            case.write("records/d.md", record.replace("}\n---\n", &links));
            let (code, out, err) = case.run(&["--decision", "D", "w"]);
            assert_eq!(
                (code, err.as_str()),
                (Some(i32::from(expected)), ""),
                "{name}"
            );
            assert_eq!(
                out.contains("D: 1 case with several events"),
                expected,
                "{out}"
            );
        }
    }

    /// An exception of Weigh that `handler` takes care of.
    const REWORK: &str = "---\nid: x\nentity: {entity_type: process-exception, entity_id: X}\nrelationships: [{type: exception-of, target: urn:mif:a}, {type: handled-by-activity, target: urn:mif:b}]\n---\n";

    #[test]
    fn work_that_an_exception_repeats_is_named_and_one_that_it_leads_on_is_counted() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let without = "records/b.md";
        for (name, from_check, from_repair, code) in [
            ("rework", to("d"), to("a"), 1),
            ("exception", String::new(), to("d"), 0),
        ] {
            let case = two_weights(name, "name: Repair", &from_check, &from_repair);
            let repair = std::fs::read_to_string(case.0.join(without)).unwrap();
            case.write(
                without,
                repair.replace(", work_outputs: [{label: Weight}]", ""),
            );
            case.write("records/x.md", REWORK);
            case.write("log", weighed(if code == 1 { &["1", "9"] } else { &["1"] }));
            let (found, out, err) = case.run(&["--decision", "D", "w"]);
            assert_eq!((found, err.as_str()), (Some(code), ""), "{name}: {out}");
            assert_eq!(
                out.contains("1 case with several events"),
                code == 1,
                "{out}"
            );
        }
        let mixed = two_weights("mixed-again", "name: Repair, flow_style: mixed", "", "");
        let repair = std::fs::read_to_string(mixed.0.join(without)).unwrap();
        mixed.write(without, repair.replace("label: Weight", "label: Other"));
        mixed.write("log", weighed(&["1", "9"]));
        let (_, out, _) = mixed.run(&["--decision", "D", "w"]);
        assert!(out.contains("1 case with several events"), "{out}");
    }

    #[test]
    fn a_text_that_one_outcome_names_is_taken_though_another_tests_a_date() {
        let test = |label: &str, value: &str| {
            format!(
                "{{label: {label}, test: {{input: Weight, operator: equal, value: '{value}'}}}}"
            )
        };
        let outcomes = [test("Open", "unknown"), test("Fixed", "2026-02-01")].join(", ");
        let found = shares("text-or-date", &outcomes, &["\"unknown\"", "\"n/a\""]);
        assert_eq!(
            found,
            r#""outcome_shares":{"D":{"Open":[1,1],"Fixed":[0,1]}},"#
        );
    }

    #[test]
    fn records_that_make_a_decision_unclear_are_refused() {
        let case = Case::new("unclear", "{label: Yes}, {label: No}, {label: ' yes'}");
        let log = weighed(&["\"yes\""]);
        let err = case.refused(&log, &["--decision", "D", "w"]);
        assert!(err.contains("the same label"), "{err}");
        case.write("records/d.md", split(TWO));
        case.write("records/b.md", REPAIR.replace("Repair it", "Weigh"));
        let err = case.refused(&log, &["--decision", "D", "w"]);
        assert!(err.contains("has the same name"), "{err}");
    }

    #[test]
    fn an_activity_that_a_process_names_twice_is_one() {
        let outcomes = "{label: Low, test: {input: Weight, operator: less, value: 5}}, {label: High, test: {input: Weight, operator: greater, value: 5}}";
        let case = Case::new("double", outcomes);
        let again = "relationships:\n- {type: has-element, target: a.md}";
        let process = PROCESS.replace("relationships:", again);
        case.write(
            "records/p.md",
            process.replace("name: Repair", "name: Repair, flow_style: mixed"),
        );
        case.write("log", weighed(&["1"]));
        let (code, _, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!((code, err.as_str()), (Some(0), ""));
    }

    #[test]
    fn a_blank_or_unreadable_value_is_no_decision() {
        let test = "{label: Then, test: {input: Weight, operator: equal, value: '2026-02-01'}}, {label: Rest, is_default: true}";
        let found = shares(
            "blank",
            test,
            &[
                "\"\"",
                "\" \"",
                "\"n/a\"",
                "\"2026-02-30\"",
                "\"2026-02-02\"",
            ],
        );
        assert_eq!(
            found,
            r#""outcome_shares":{"D":{"Then":[0,1],"Rest":[1,1]}},"#
        );
    }

    #[test]
    fn a_xes_log_is_counted_by_what_can_be_used() {
        let test = |label: &str, value: &str| {
            format!("{{label: {label}, test: {{input: Weight, operator: equal, value: {value}}}}}")
        };
        let case = Case::new(
            "xes",
            &[test("Is", "true"), test("Not", "false")].join(", "),
        );
        let event = |value: &str| {
            format!(
                "<event><string key='concept:name' value='Weigh'/><boolean key='w' value='{value}'/></event>"
            )
        };
        let start = "<event><string key='concept:name' value='Phone'/><string key='lifecycle:transition' value='start'/></event>";
        case.write(
            "log",
            format!(
                "<log><trace>{}{}{start}</trace><trace/><trace><event/></trace></log>",
                event("1"),
                event("0")
            ),
        );
        let (_, out, err) = case.run(&["--decision", "D", "w", "--without", "Phone", "Weigh"]);
        assert_eq!(err, "");
        assert!(out.contains("\"Phone\"\n  ],\n  \"without\""), "{out}");
        let out: String = out.split_whitespace().collect::<Vec<_>>().join(" ");
        for expected in [
            "\"cases\": 1,",
            "\"D\": { \"Is\": [ 1, 2 ], \"Not\": [ 1, 2 ] }",
            "\"1 trace without a name, each counted as a case\"",
            "\"2 traces without an event that has a name\"",
            "\"of\": 0",
        ] {
            assert!(out.contains(expected), "{expected}: {out}");
        }
    }

    #[test]
    fn a_trace_without_a_name_is_never_another_trace() {
        let case = Case::new("names", TWO);
        let event = "<event><string key='concept:name' value='T'/></event>";
        case.write("log", format!("<log><trace>{event}</trace><trace><string key='concept:name' value='trace number 1'/>{event}</trace></log>"));
        let (_, out, _) = case.run(&[]);
        assert!(out.contains("\"cases\": 2"), "{out}");
    }

    #[test]
    fn an_outcome_without_a_test_is_taken_by_its_label() {
        let found = shares(
            "labels",
            TWO,
            &["\"YES\"", "\" no \"", "\"no\"", "\"maybe\""],
        );
        assert_eq!(found, r#""outcome_shares":{"D":{"Yes":[1,3],"No":[2,3]}},"#);
    }

    #[test]
    fn each_operator_chooses_the_outcome_whose_test_holds() {
        let test = |label: &str, test: &str| {
            format!("{{label: {label}, test: {{input: Weight, {test}}}}}")
        };
        let rest = "{label: Rest, is_default: true}";
        for (name, outcomes, values, expected) in [
            (
                "less",
                [
                    test("Low", "operator: less, value: 5"),
                    test("High", "operator: greater, value: 5"),
                ]
                .join(", "),
                // 5 meets neither, and a text cannot be compared
                &["4.9", "\"4\"", "5.1", "5", "\"heavy\""][..],
                r#"{"Low":[2,3],"High":[1,3]}"#,
            ),
            (
                "between",
                [
                    test("In", "operator: between, value: [2, 4]"),
                    rest.to_owned(),
                ]
                .join(", "),
                &["2", "4", "4.1", "\"heavy\""],
                r#"{"In":[2,3],"Rest":[1,3]}"#,
            ),
            (
                "dates",
                [
                    test("Old", "operator: less, value: '2026-02-01'"),
                    test("New", "operator: greater, value: '2026-01-31'"),
                ]
                .join(", "),
                // A date and time counts by its date, in the zone that it is written in
                &[
                    "\"2026-01-31\"",
                    "\"2026-02-01\"",
                    "\"2026-02-30\"",
                    "3",
                    "\"2026-01-31T23:30:00.000-05:00\"",
                    "\"2026-02-01T00:00:00\"",
                    "\"2026-02-01 at noon\"",
                ],
                r#"{"Old":[2,4],"New":[2,4]}"#,
            ),
            (
                "day",
                [
                    test("Then", "operator: equal, value: '2026-02-01'"),
                    rest.to_owned(),
                ]
                .join(", "),
                &["\"2026-02-01T10:00:00Z\"", "\"2026-02-02T10:00:00Z\""],
                r#"{"Then":[1,2],"Rest":[1,2]}"#,
            ),
            (
                "one-of",
                [
                    test("Some", "operator: one-of, value: [a, b]"),
                    test("C", "operator: not-equal, value: a"),
                ]
                .join(", "),
                // b meets both, so it shows no single outcome
                &["\"a\"", "\"b\"", "\"c\""],
                r#"{"Some":[1,2],"C":[1,2]}"#,
            ),
            (
                "kinds",
                [
                    test("Is", "operator: equal, value: true"),
                    test("One", "operator: equal, value: false"),
                ]
                .join(", "),
                &["true", "\" False\"", "1"],
                r#"{"Is":[1,2],"One":[1,2]}"#,
            ),
            (
                "numbers",
                [
                    test("One", "operator: equal, value: 1"),
                    test("Two", "operator: equal, value: 2"),
                ]
                .join(", "),
                &["1.0", "\"2\"", "null"],
                r#"{"One":[1,2],"Two":[1,2]}"#,
            ),
        ] {
            let found = shares(name, &outcomes, values);
            assert_eq!(
                found,
                format!("\"outcome_shares\":{{\"D\":{expected}}},"),
                "{name}"
            );
        }
    }

    #[test]
    fn two_large_neighbours_are_not_the_same_number() {
        let test = |label: &str, value: u64| {
            format!("{{label: {label}, test: {{input: Weight, operator: equal, value: {value}}}}}")
        };
        let limit = 1 << 53;
        let outcomes = [test("One", limit), test("Two", limit + 1)].join(", ");
        let found = shares("neighbours", &outcomes, &["9007199254740993"]);
        assert_eq!(
            found,
            r#""outcome_shares":{"D":{"One":[0,1],"Two":[1,1]}},"#
        );
    }

    #[test]
    fn a_decision_that_no_event_shows_has_no_shares() {
        let case = Case::new("no-shares", TWO);
        case.write("log", weighed(&["\"maybe\""]));
        let (code, out, _) = case.run(&["--decision", "D", "w"]);
        assert_eq!(code, Some(1));
        assert!(out.contains("\"outcome_shares\": {}"), "{out}");
        assert!(out.contains("D: no event shows an outcome"), "{out}");
    }

    #[test]
    fn a_log_starting_with_a_byte_order_mark_is_read() {
        let case = Case::new("mark", TWO);
        case.write("log", format!("\u{feff}{}", weighed(&["1"])));
        assert_eq!(case.run(&[]).0, Some(0));
    }

    #[test]
    fn the_record_is_new_names_no_case_and_keeps_its_id() {
        let case = Case::new("record", TWO);
        let log = weighed(&["\"yes\""]).replace("\"x\"", "\"Ana Invented\"");
        case.write(
            "log",
            log.replace("\"Weigh\"", "\"no\\u007f | <b> &lt;\\u2028\""),
        );
        let options = [
            "--without",
            "no\u{7f} | <b> &lt;\u{2028}",
            "Repair it",
            "--id",
            "RUN",
            "--out",
        ];
        let to = |file| [&options[..], &[file]].concat();
        for (id, expected) in [("D", "another record has it"), (" ", "it is empty")] {
            let (code, _, err) = case.run(&["--id", id, "--out", "one.md"]);
            assert_eq!(code, Some(4));
            assert!(
                err.contains(expected) && !case.0.join("one.md").exists(),
                "{err}"
            );
        }
        let (code, out, err) = case.run(&to("one.md"));
        assert_eq!((code, err.as_str()), (Some(0), ""));
        assert!(out.contains("Ana Invented"));
        let one = std::fs::read_to_string(case.0.join("one.md")).unwrap();
        assert!(!one.contains("Ana"), "{one}");
        assert!(
            one.contains("\n    - \"no\\u007f | <b> &lt;\\u2028\"\n"),
            "{one}"
        );
        assert!(
            one.contains("\n| no  \\| \\<b\\> \\&lt;\u{2028} | 1 |\n"),
            "{one}"
        );
        assert!(one.contains("| Repair it | 1 | 1 |"), "{one}");

        let (code, out, err) = case.run(&to("one.md"));
        assert_eq!((code, out.as_str()), (Some(3), ""));
        assert!(err.contains("'one.md' is already there"), "{err}");
        assert_eq!(std::fs::read_to_string(case.0.join("one.md")).unwrap(), one);

        let (code, _, err) = case.run(&[&to("two.md")[..], &["--log-ref", ""]].concat());
        assert_eq!(code, Some(4));
        assert!(err.contains("the address of the log is empty"), "{err}");

        let (code, _, err) = case.run(&to("absent/one.md"));
        assert_eq!(code, Some(5));
        assert!(err.contains("cannot write"), "{err}");

        case.run(&to("two.md"));
        let two = std::fs::read_to_string(case.0.join("two.md")).unwrap();
        assert_eq!(one.lines().nth(1), two.lines().nth(1));
    }
}
