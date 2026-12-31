//! `business-process import-log` as a person runs it. The counts that were made by hand are held
//! to the command in `tests/test_log_import.py`.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod import_log {
    use std::path::PathBuf;
    use std::process::Command;

    use crate::temporary::temporary;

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
            let folder = temporary().join(format!("import-log-{name}"));
            if folder.exists() {
                std::fs::remove_dir_all(&folder).unwrap();
            }
            std::fs::create_dir_all(folder.join("records")).unwrap();
            std::fs::create_dir_all(folder.join(".mif")).unwrap();
            // A bundle of its own, or the records of all tests would count as one set
            std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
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

        /// Puts another text in place of one in a file.
        fn change(&self, name: &str, from: &str, to: &str) {
            let text = std::fs::read_to_string(self.0.join(name)).unwrap();
            assert!(text.contains(from), "{text}");
            self.write(name, text.replace(from, to));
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

    /// A log where one item after the other was weighed once, each with one of the values.
    fn weighed(values: &[&str]) -> String {
        let event = |(place, value): (usize, &&str)| {
            format!(
                r#"{{"id":"e{place}","type":"Weigh","time":"2026-01-01T00:00:00Z","attributes":[{{"name":"w","value":{value}}}],"relationships":[{{"objectId":"x{place}","qualifier":""}}]}}"#
            )
        };
        let events: Vec<String> = values.iter().enumerate().map(event).collect();
        let object = |place| format!(r#"{{"id":"x{place}","type":"item"}}"#);
        let objects: Vec<String> = (0..values.len()).map(object).collect();
        let (objects, events) = (objects.join(","), events.join(","));
        format!(r#"{{"objects":[{objects}],"events":[{events}]}}"#)
    }

    fn shares(name: &str, outcomes: &str, values: &[&str]) -> String {
        let case = Case::new(name, outcomes);
        case.write("log", weighed(values));
        let (_, out, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!(err, "");
        let start = out.find("\"decision_counts\"").unwrap();
        let end = out.find("\"unclear_counts\"").unwrap();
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

    /// Weighs once with 1, then gives 9 in another way, with what happens in between.
    fn in_one_case(steps: &[(&str, &str)]) -> String {
        let event = |(place, (activity, value)): (usize, &(&str, &str))| {
            format!(
                r#"{{"id":"e{place}","type":"{activity}","time":"2026-01-0{}T00:00:00Z","attributes":[{{"name":"w","value":"{value}"}}],"relationships":[{{"objectId":"x"}}]}}"#,
                place + 1
            )
        };
        // The log is not in the order of time
        let events: Vec<String> = steps.iter().enumerate().map(event).rev().collect();
        format!(
            r#"{{"objects":[{{"id":"x","type":"item"}}],"events":[{}]}}"#,
            events.join(",")
        )
    }

    /// An exception of Weigh that Repair it takes care of.
    const REWORK: &str = "---\nid: x\nentity: {entity_type: process-exception, entity_id: X}\nrelationships: [{type: exception-of, target: urn:mif:a}, {type: handled-by-activity, target: urn:mif:b}]\n---\n";
    const AGAIN: &str = "given again before the decision, so only the last one counts";
    const UNSURE: &str = "does not show whether the decision was made";

    /// A flow and the events of one case in it.
    struct Way {
        name: &'static str,
        /// Where Weigh, Repair it and the split lead.
        links: [&'static str; 3],
        /// What there is besides: Repair it gives a weight, or takes care of an exception of Weigh.
        has: &'static str,
        /// The values of the events. Repair it has 9 or none.
        steps: &'static [(&'static str, &'static str)],
        /// How often the weight was low, and how often high.
        taken: [usize; 2],
        note: &'static str,
    }

    const TWO_STEPS: &[(&str, &str)] = &[("Weigh", "1"), ("Repair it", "9")];
    const THREE_STEPS: &[(&str, &str)] = &[("Weigh", "1"), ("Repair it", ""), ("Weigh", "9")];
    const STEPS_WITH_A_GAP: &[(&str, &str)] = &[("Weigh", "1"), ("Weigh", "9")];

    #[rustfmt::skip]
    const WAYS: [Way; 10] = [
        Way { name: "replaced", links: ["b", "d", ""], has: "weight", steps: TWO_STEPS, taken: [0, 1], note: AGAIN },
        Way { name: "one-of-two", links: ["b d", "d", ""], has: "weight", steps: TWO_STEPS, taken: [0, 1], note: AGAIN },
        Way { name: "rework", links: ["d", "a", ""], has: "exception", steps: THREE_STEPS, taken: [0, 1], note: AGAIN },
        Way { name: "loop", links: ["d", "a", "b"], has: "", steps: THREE_STEPS, taken: [1, 1], note: "" },
        Way { name: "loop-of-two", links: ["d", "d", "b"], has: "weight", steps: TWO_STEPS, taken: [1, 1], note: "" },
        Way { name: "gap", links: ["a d", "a", "b"], has: "", steps: STEPS_WITH_A_GAP, taken: [0, 1], note: UNSURE },
        Way { name: "no-gap", links: ["a d", "a", "b"], has: "", steps: THREE_STEPS, taken: [1, 1], note: "" },
        Way { name: "not-modeled", links: ["d", "d", ""], has: "weight", steps: TWO_STEPS, taken: [1, 1], note: UNSURE },
        Way { name: "after", links: ["d", "", "b"], has: "weight", steps: TWO_STEPS, taken: [1, 0], note: "" },
        Way { name: "exception", links: ["", "d", ""], has: "exception", steps: &[("Weigh", "1")], taken: [1, 0], note: "does not show that the case came to the decision" },
    ];

    #[test]
    fn a_value_counts_if_the_split_was_reached_with_it() {
        let to = |target: &str| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let all = |targets: &str| {
            targets
                .split_whitespace()
                .map(to)
                .collect::<Vec<_>>()
                .join(", ")
        };
        for way in WAYS {
            let [check, repair, split] = way.links.map(all);
            let case = two_weights(way.name, "name: Repair", &check, &repair);
            if way.has != "weight" {
                case.change("records/b.md", "label: Weight", "label: Other");
            }
            if way.has == "exception" {
                case.write("records/x.md", REWORK);
            }
            let links = format!("}}\nrelationships: [{split}]\n---\n");
            case.change("records/d.md", "}\n---\n", &links);
            case.write("log", in_one_case(way.steps));
            let (code, out, err) = case.run(&["--decision", "D", "w"]);
            let expected = Some(i32::from(!way.note.is_empty()));
            assert_eq!((code, err.as_str()), (expected, ""), "{}: {out}", way.name);
            assert!(out.contains(way.note), "{}: {out}", way.name);
            let out: String = out.split_whitespace().collect();
            let [low, high] = way.taken;
            let of = low + high;
            let expected = format!("\"D\":{{\"Low\":[{low},{of}],\"High\":[{high},{of}]}}");
            assert!(out.contains(&expected), "{}: {out}", way.name);
        }
    }

    #[test]
    fn without_an_order_or_a_time_the_last_value_counts_and_that_is_said() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let mixed = "name: Repair, flow_style: mixed";
        let case = two_weights("mixed", mixed, &to("d"), &to("d"));
        let (code, _, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!(code, Some(4));
        assert!(err.contains("in no stated order"), "{err}");

        let twice = in_one_case(&[("Weigh", "9"), ("Weigh", "1")]);
        let case = two_weights("mixed-one", mixed, "", "");
        let record = std::fs::read_to_string(case.0.join("records/b.md")).unwrap();
        case.write(
            "records/b.md",
            record.replace("label: Weight", "label: Other"),
        );
        case.write("log", &twice);
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(out.contains(UNSURE) && out.contains(AGAIN), "{out}");

        let case = two_weights(
            "timeless",
            "name: Repair",
            &format!("{}, {}", to("a"), to("d")),
            "",
        );
        case.write("log", twice.replace("2026-01-01T00:00:00Z", "in January"));
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(out.contains(UNSURE), "{out}");
        // The order of the log is all there is. In it the second day comes before the first
        let three = in_one_case(&[("Weigh", "1"), ("Weigh", "2"), ("Weigh", "9")]);
        case.write("log", three.replace("2026-01-03T00:00:00Z", ""));
        let (_, all, _) = case.run(&["--decision", "D", "w"]);
        assert!(
            all.contains(&format!("2 events where the log {UNSURE}")),
            "{all}"
        );
        let out: String = out.split_whitespace().collect();
        assert!(out.contains("\"Low\":[0,1],\"High\":[1,1]"), "{out}");
    }

    #[test]
    fn a_value_is_not_lost_to_an_event_that_says_less() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let links = format!("{}, {}", to("a"), to("d"));
        let steps = [("Weigh", "1"), ("Repair it", ""), ("Weigh", "9")];
        let run = |name: &str, change: &dyn Fn(&Case, String) -> String| {
            let case = two_weights(name, "name: Repair", &links, "");
            case.change("records/b.md", "label: Weight", "label: Other");
            let log = change(&case, in_one_case(&steps));
            case.write("log", log);
            let (_, out, err) = case.run(&["--decision", "D", "w"]);
            assert_eq!(err, "");
            let shares: String = out.split_whitespace().collect();
            (shares.contains("\"Low\":[0,1],\"High\":[1,1]"), out)
        };
        let (_, out) = run("no-value", &|_, log| log.replace("\"9\"", "\" \""));
        assert!(
            !out.contains(AGAIN) && out.contains("w has no value"),
            "{out}"
        );
        let shares: String = out.split_whitespace().collect();
        assert!(shares.contains("\"Low\":[1,1]"), "{out}");
        // The log is in the wrong order, and an event that shows nothing has no time
        let (is_last, out) = run("other-time", &|_, log| {
            log.replace("2026-01-02T00:00:00Z", "")
        });
        assert!(is_last && !out.contains(UNSURE), "{out}");
        let (_, out) = run("same-time", &|_, log| {
            log.replace("2026-01-03", "2026-01-01")
        });
        assert!(out.contains(UNSURE), "{out}");
        let (_, out) = run("shared-name", &|case, log| {
            let other = |id: &str| {
                REPAIR
                    .replace("id: b", &format!("id: {id}"))
                    .replace(" B,", &format!(" {id},"))
            };
            // One of the two comes after the split
            let after = format!("}}\nrelationships: [{}]\n---\n", to("b"));
            case.change("records/d.md", "}\n---\n", &after);
            case.write("records/e.md", other("e"));
            case.change(
                "records/p.md",
                "- {type: has-element, target: urn:mif:j}",
                "- {type: has-element, target: urn:mif:e}",
            );
            log
        });
        assert!(out.contains(UNSURE), "{out}");
    }

    #[test]
    fn a_case_that_goes_another_way_than_to_the_split_is_named() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let links = format!("{}, {}", to("b"), to("d"));
        let case = two_weights("elsewhere", "name: Repair", &links, "");
        case.change("records/b.md", "label: Weight", "label: Other");
        case.write("log", in_one_case(&[("Weigh", "1"), ("Repair it", "")]));
        let (code, out, _) = case.run(&["--decision", "D", "w"]);
        assert_eq!(code, Some(1));
        assert!(
            out.contains("1 event after which the case went on another way"),
            "{out}"
        );

        // Also if the case comes back by a way that the records do not have
        let steps = [("Weigh", "1"), ("Repair it", ""), ("Weigh", "9")];
        case.write("log", in_one_case(&steps));
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(
            out.contains("1 event after which the case went on another way"),
            "{out}"
        );

        // Another case of the same event does not leave the way
        let log = in_one_case(&steps[..2]);
        let log = log.replace(
            "{\"id\":\"x\",\"type\":\"item\"}",
            "{\"id\":\"x\",\"type\":\"item\"},{\"id\":\"y\",\"type\":\"item\"}",
        );
        let (rest, weigh) = log.split_at(log.find("{\"id\":\"e0\"").unwrap());
        let weigh = weigh.replace(
            "[{\"objectId\":\"x\"}]",
            "[{\"objectId\":\"x\"},{\"objectId\":\"y\"}]",
        );
        case.write("log", format!("{rest}{weigh}"));
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(
            out.contains("1 event of several cases") && !out.contains("another way"),
            "{out}"
        );
    }

    /// The flow from Weigh by way of the split to Repair it, and back to Weigh.
    fn round(name: &str, from_weigh: &str, steps: &[(&str, &str)]) -> Case {
        let to = |target: &str| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let links: Vec<String> = from_weigh.split_whitespace().map(to).collect();
        let case = two_weights(name, "name: Repair", &links.join(", "), &to("a"));
        case.change("records/b.md", "label: Weight", "label: Other");
        let after = format!("}}\nrelationships: [{}]\n---\n", to("b"));
        case.change("records/d.md", "}\n---\n", &after);
        case.write("log", in_one_case(steps));
        case
    }

    #[test]
    fn a_decision_that_the_log_shows_is_not_doubted() {
        let steps = [("Weigh", "1"), ("Repair it", ""), ("Weigh", "9")];
        let both = "\"Low\":[1,2],\"High\":[1,2]";
        let run = |case: &Case| {
            let (_, out, err) = case.run(&["--decision", "D", "w"]);
            assert_eq!(err, "");
            let shares: String = out.split_whitespace().collect();
            (shares.contains(both), out)
        };
        // Two activities that show the decision have one name
        let case = round("same-weigh", "d", &steps);
        let weigh = std::fs::read_to_string(case.0.join("records/a.md")).unwrap();
        case.write(
            "records/e.md",
            weigh
                .replace("id: a", "id: e")
                .replace("entity_id: A", "entity_id: E"),
        );
        case.change(
            "records/p.md",
            "- {type: has-element, target: urn:mif:j}",
            "- {type: has-element, target: urn:mif:e}",
        );
        let (has_both, out) = run(&case);
        assert!(has_both && !out.contains(UNSURE), "{out}");

        // An event without a time may come after the split, where the log is not in order
        let case = round("no-order", "a d", &steps);
        case.change("log", "2026-01-02T00:00:00Z", "");
        let (_, out) = run(&case);
        assert!(out.contains(UNSURE), "{out}");

        // An event without a time counts where the log is in order
        let case = round("in-order", "a d", &steps);
        let log = std::fs::read_to_string(case.0.join("log")).unwrap();
        let mut log: serde_json::Value = serde_json::from_str(&log).unwrap();
        log["events"].as_array_mut().unwrap().reverse();
        log["events"][1]["time"] = "".into();
        case.write("log", log.to_string());
        let (has_both, out) = run(&case);
        assert!(has_both && !out.contains(UNSURE), "{out}");
    }

    #[test]
    fn a_step_that_runs_beside_the_split_is_no_other_way() {
        let to = |target| format!("{{type: followed-by, target: urn:mif:{target}}}");
        let case = two_weights("beside", "name: Repair", &to("j"), "");
        case.change("records/b.md", "label: Weight", "label: Other");
        let both = format!("}}\nrelationships: [{}, {}]\n---\n", to("b"), to("d"));
        let fork = JOIN.replace("exclusive, direction: join", "parallel, direction: split");
        case.write("records/j.md", fork.replace("}\n---\n", &both));
        case.write("log", in_one_case(&[("Weigh", "1"), ("Repair it", "")]));
        let (code, out, err) = case.run(&["--decision", "D", "w"]);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");

        // At an event-based split only one way is taken, so the other one leads elsewhere
        let another = "1 event after which the case went on another way";
        case.change("records/j.md", "parallel", "event-based");
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(out.contains(another), "{out}");

        // A fork whose ways joined again before the value says nothing about what comes after it
        let case = two_weights(
            "joined",
            "name: Repair",
            &format!("{}, {}", to("b"), to("d")),
            "",
        );
        case.change("records/b.md", "label: Weight", "label: Other");
        let both = format!("}}\nrelationships: [{}, {}]\n---\n", to("a"), to("e"));
        case.write("records/j.md", fork.replace("}\n---\n", &both));
        let side = REPAIR
            .replace("id: b", "id: e")
            .replace(" B, name: Repair it", " E, name: Tell");
        let back = format!("}}\nrelationships: [{}]\n---\n", to("a"));
        case.write("records/e.md", side.replace("}\n---\n", &back));
        case.write("log", in_one_case(&[("Weigh", "1"), ("Repair it", "")]));
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(out.contains(another), "{out}");

        // The place of an event without a time is not known at the end of the log
        let log = in_one_case(&[("Repair it", ""), ("Weigh", "1")]);
        case.write("log", log.replace("2026-01-01T00:00:00Z", ""));
        let (_, out, _) = case.run(&["--decision", "D", "w"]);
        assert!(!out.contains(another), "{out}");
    }

    #[test]
    fn a_zone_that_is_only_named_is_not_taken_for_utc() {
        let case = Case::new("zone", TWO);
        case.write(
            "log",
            weighed(&["1"]).replace("00:00:00Z", "00:00:00[Europe/Berlin]"),
        );
        let (_, out, _) = case.run(&[]);
        assert!(
            out.contains("1 event without a time that can be read"),
            "{out}"
        );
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
            r#""decision_counts":{"D":{"Open":[1,2],"Fixed":[0,2]}},"#
        );
    }

    #[test]
    fn records_that_make_a_decision_unclear_are_refused() {
        let case = Case::new("unclear", "{label: Yes}, {label: No}, {label: ' yes'}");
        let log = weighed(&["\"yes\""]);
        let err = case.refused(&log, &["--decision", "D", "w"]);
        assert!(err.contains("the same label"), "{err}");
        let log_two = weighed(&["1"]);
        let labels = "{label: m, test: {input: Weight, operator: less, value: 5}}, {label: M, test: {input: Weight, operator: greater, value: 5}}";
        case.write("records/d.md", split(labels));
        case.write("log", log_two);
        assert_eq!(case.run(&["--decision", "D", "w"]).0, Some(0));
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
            r#""decision_counts":{"D":{"Then":[0,3],"Rest":[1,3]}},"#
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
        assert_eq!(
            found,
            r#""decision_counts":{"D":{"Yes":[1,4],"No":[2,4]}},"#
        );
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
                r#"{"Low":[2,5],"High":[1,5]}"#,
            ),
            (
                "between",
                [
                    test("In", "operator: between, value: [2, 4]"),
                    rest.to_owned(),
                ]
                .join(", "),
                &["2", "4", "4.1", "\"heavy\""],
                r#"{"In":[2,4],"Rest":[1,4]}"#,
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
                r#"{"Old":[2,7],"New":[2,7]}"#,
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
                r#"{"Some":[1,3],"C":[1,3]}"#,
            ),
            (
                "kinds",
                [
                    test("Is", "operator: equal, value: true"),
                    test("One", "operator: equal, value: false"),
                ]
                .join(", "),
                &["true", "\" False\"", "1"],
                r#"{"Is":[1,3],"One":[1,3]}"#,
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
                format!("\"decision_counts\":{{\"D\":{expected}}},"),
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
            r#""decision_counts":{"D":{"One":[0,1],"Two":[1,1]}},"#
        );
    }

    #[test]
    fn a_decision_whose_outcome_no_event_shows_is_counted_as_unclear() {
        let case = Case::new("no-shares", TWO);
        case.write("log", weighed(&["\"maybe\""]));
        let (code, out, _) = case.run(&["--decision", "D", "w"]);
        assert_eq!(code, Some(1));
        let found: serde_json::Value = serde_json::from_str(&out).unwrap();
        let expected = serde_json::json!({"D": {"Yes": [0, 1], "No": [0, 1]}});
        assert_eq!(found["decision_counts"], expected);
        assert_eq!(found["unclear_counts"], serde_json::json!({"D": 1}));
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
        let log = weighed(&["\"yes\""]).replace("\"x0\"", "\"Ana Invented\"");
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
