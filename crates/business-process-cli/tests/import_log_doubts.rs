//! What `business-process import-log` says about a decision that the log leaves in doubt. The first
//! examples come from an independent count that was made from the documentation alone.

#[cfg(test)]
mod import_log_doubts {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;
    use std::path::Path;
    use std::process::Command;

    use serde_json::{Value, json};

    /// One case in one process, and what the counts of its split D have to say.
    struct Example {
        name: &'static str,
        /// Each step and those after it. A step that starts with a small letter is an event, `D` and
        /// `D…` are exclusive splits, `P…` parallel ones, and `J…` parallel joins.
        flow: &'static str,
        /// The step that gives the value, or several.
        gives: &'static str,
        /// Each event as `Activity@hour=value`, in the order of the log. Both ends can be left out.
        log: &'static str,
        /// How often the first and the second way were taken: `ok` leads to the first.
        taken: [usize; 2],
        /// A part of each note about the split.
        notes: &'static [&'static str],
    }

    const UNSURE: &str = "1 event where the log does not show whether the decision was made";
    const TWO_UNSURE: &str = "2 events where the log does not show whether the decision was made";
    const AGAIN: &str = "1 event whose value was given again before the decision";
    const ELSEWHERE: &str = "1 event after which the case went on another way";
    const STOPPED: &str =
        "1 event after which the log does not show that the case came to the decision";
    const AGAINST: &str =
        "1 case that went on the way of another outcome than the value stands for";
    const MORE: &str = "1 case that passed the decision more often than it has values";

    const TWO_VALUES: &str = "start>First First>Second Second>D D>Go,Stop Go>end Stop>end";
    const LOOP: &str = "start>Check Check>D D>Go,Repair Repair>Check Go>end";
    const PACK: &str = "start>Weigh Weigh>Pack Pack>D D>Go,Repack Repack>Pack Go>end";
    const AROUND: &str =
        "start>Check Check>D1 D1>D,Refuse D>Send,Hold Send>Tell Hold>Tell Refuse>Tell Tell>end";

    #[rustfmt::skip]
    const EXAMPLES: [Example; 27] = [
        Example { name: "same-moment", flow: TWO_VALUES, gives: "First Second", log: "First@1=bad Go@2 Second@2=ok", taken: [1, 1], notes: &[UNSURE] },
        Example { name: "one-missing-time", flow: LOOP, gives: "Check", log: "Check@3=ok Go@4 Check@1=bad Repair@2 Check=bad", taken: [1, 2], notes: &[TWO_UNSURE] },
        Example { name: "one-missing-time-2", flow: TWO_VALUES, gives: "First Second", log: "Go@6 First@1=bad Go@5 Second=ok", taken: [1, 1], notes: &[UNSURE] },
        Example { name: "way-after-a-join", flow: "start>Check Check>P P>A,B A>J B>J J>D1 D1>D,Refuse D>Send,Hold Refuse>end Send>end Hold>end", gives: "Check", log: "Check@1=ok A@2 B@3 Refuse@4", taken: [1, 0], notes: &[ELSEWHERE] },
        Example { name: "way-without-a-join", flow: AROUND, gives: "Check", log: "Check@1=ok Refuse@4", taken: [1, 0], notes: &[ELSEWHERE] },
        Example { name: "value-against-way", flow: LOOP, gives: "Check", log: "Check@1=ok Repair@2 Check@3=ok Go@4", taken: [2, 0], notes: &[AGAINST] },
        Example { name: "decided-again-with-one-value", flow: PACK, gives: "Weigh", log: "Weigh@1=bad Pack@2 Repack@3 Pack@4 Repack@5 Pack@6 Go@7", taken: [0, 1], notes: &[MORE] },
        Example { name: "stopped-before-the-split", flow: PACK, gives: "Weigh", log: "Weigh@1=bad", taken: [0, 1], notes: &[STOPPED] },
        // The next value alone shows that the case went back, though the first one says it went on
        Example { name: "back-without-a-step", flow: LOOP, gives: "Check", log: "Check@1=ok Check@2=ok", taken: [2, 0], notes: &[AGAINST] },
        // Without a time, nobody knows whether the next value came later
        Example { name: "back-at-no-time", flow: LOOP, gives: "Check", log: "Check@1=ok Check=ok", taken: [2, 0], notes: &[UNSURE] },
        Example { name: "back-as-the-value-says", flow: LOOP, gives: "Check", log: "Check@1=bad Check@2=ok", taken: [1, 1], notes: &[] },
        // What these say has to stay quiet where nothing is wrong
        Example { name: "all-in-order", flow: LOOP, gives: "Check", log: "Check@1=bad Repair@2 Check@3=ok Go@4", taken: [1, 1], notes: &[] },
        Example { name: "packed", flow: PACK, gives: "Weigh", log: "Weigh@1=bad Pack@2 Repack@3 Pack@4 Go@5", taken: [0, 1], notes: &[MORE] },
        Example { name: "packed-again-and-again", flow: "start>Weigh Weigh>Pack Pack>D D>Go,Pack Go>end", gives: "Weigh", log: "Weigh@1=bad Pack@2 Pack@3 Pack@4", taken: [0, 1], notes: &[MORE] },
        Example { name: "came-to-the-split", flow: PACK, gives: "Weigh", log: "Weigh@1=bad Pack@2", taken: [0, 1], notes: &[] },
        // The later step can be reached by the split, and by the way around it
        Example { name: "a-later-step-of-both", flow: AROUND, gives: "Check", log: "Check@1=ok Tell@4", taken: [1, 0], notes: &[ELSEWHERE] },
        Example { name: "a-later-step-after-the-split", flow: AROUND, gives: "Check", log: "Check@1=ok Send@2 Tell@4", taken: [1, 0], notes: &[] },
        // Every step has one before it, so nothing says where a case begins
        Example { name: "no-start", flow: "Check>D D>Go,Repair Repair>Check Go>end", gives: "Check", log: "Check@1=ok Go@2", taken: [1, 0], notes: &[] },
        // The step beside the decision, and what comes when both ways meet after it
        Example { name: "beside", flow: "start>Check Check>P P>A,D A>J D>Go,Stop Go>J Stop>J J>Tell Tell>end", gives: "Check", log: "Check@1=ok Go@2 A@3 Tell@4", taken: [1, 0], notes: &[] },
        Example { name: "beside-without-its-way", flow: "start>Check Check>P P>A,D A>J D>Go,Stop Go>J Stop>J J>Tell Tell>end", gives: "Check", log: "Check@1=ok A@3 Tell@4", taken: [1, 0], notes: &[] },
        // Two steps after the split that run at the same time are one pass
        Example { name: "both-after", flow: "start>Check Check>D D>P,Repair P>Go,Tell Go>J Tell>J J>end Repair>Check", gives: "Check", log: "Check@1=ok Go@2 Tell@3", taken: [1, 0], notes: &[] },
        // A join waits for each way
        Example { name: "one-way-is-missing", flow: "start>Check Check>P P>A,B A>J B>J J>D D>Go,Stop Go>end Stop>end", gives: "Check", log: "Check@1=ok A@2", taken: [1, 0], notes: &[STOPPED] },
        Example { name: "no-way-is-missing", flow: "start>Check Check>P P>A,B A>J B>J J>D D>Go,Stop Go>end Stop>end", gives: "Check", log: "Check@1=ok A@2 B@3", taken: [1, 0], notes: &[] },
        // The case passed the split, but nobody wrote down how
        Example { name: "no-value", flow: LOOP, gives: "Check", log: "Check@1 Repair@2 Check@3=ok Go@4", taken: [1, 0], notes: &["where w has no value", MORE] },
        // An event at the moment of the second value may lie before it
        Example { name: "same-moment-after", flow: TWO_VALUES, gives: "First Second", log: "First@1=bad Second@2=ok Go@2", taken: [1, 0], notes: &[AGAIN, UNSURE] },
        Example { name: "another-moment-after", flow: TWO_VALUES, gives: "First Second", log: "First@1=bad Second@2=ok Go@3", taken: [1, 0], notes: &[AGAIN] },
        Example { name: "two-values-at-once", flow: LOOP, gives: "Check", log: "Check@1=bad Check@1=ok", taken: [1, 1], notes: &[UNSURE] },
    ];

    fn record(id: &str, entity: &Value, next: &[&str], link: &str) -> String {
        let to = |target: &&str| json!({"type": link, "target": format!("urn:mif:{target}")});
        let links: Value = next.iter().map(to).collect();
        let front = json!({"id": id, "entity": entity, "relationships": links});
        format!("---\n{front}\n---\n")
    }

    /// The entity of a step, without what only some steps have.
    fn entity(name: &str) -> Value {
        let gateway = |kind: &str, direction: &str| json!({"entity_type": "decision-point", "entity_id": name, "gateway_kind": kind, "direction": direction});
        let is_gateway = name.len() == 1 || name.ends_with(char::is_numeric);
        match name.chars().next().unwrap() {
            'D' if is_gateway => gateway("exclusive", "split"),
            'P' if is_gateway => gateway("parallel", "split"),
            'J' if is_gateway => gateway("parallel", "join"),
            c if c.is_lowercase() => json!({"entity_type": "process-event", "entity_id": name}),
            _ => json!({"entity_type": "process-activity", "entity_id": name, "name": name}),
        }
    }

    /// An outcome that leads to a step.
    fn leading((outcome, target): (&Value, &&str)) -> Value {
        let mut outcome = outcome.clone();
        outcome["target_id"] = json!(target);
        outcome
    }

    /// Writes the records of a process.
    fn write_process(folder: &Path, flow: &str, gives: &str, output: &Value, outcomes: &[Value]) {
        let steps: Vec<(&str, &str)> = (flow.split_whitespace())
            .map(|step| step.split_once('>').unwrap())
            .collect();
        for (name, next) in &steps {
            let next: Vec<&str> = next.split(',').collect();
            let mut entity = entity(name);
            if *name == "D" {
                let more = outcomes.iter().skip(next.len()).cloned();
                let named = outcomes.iter().zip(&next).map(leading);
                entity["outcomes"] = named.chain(more).collect();
            } else if gives.split_whitespace().any(|one| one == *name) {
                entity["work_outputs"] = json!([output]);
            }
            let text = record(name, &entity, &next, "followed-by");
            std::fs::write(folder.join(format!("{name}.md")), text).unwrap();
        }
        let end = record("end", &entity("end"), &[], "");
        std::fs::write(folder.join("end.md"), end).unwrap();
        let names: Vec<&str> = steps.iter().map(|step| step.0).chain(["end"]).collect();
        let process =
            json!({"entity_type": "process-definition", "entity_id": "Whole", "name": "All of it"});
        let text = record("whole", &process, &names, "has-element");
        std::fs::write(folder.join("whole.md"), text).unwrap();
    }

    /// Puts another text in place of one in a record.
    fn change(folder: &Path, name: &str, from: &str, to: &str) {
        let file = folder.join(format!("{name}.md"));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(from), "{text}");
        std::fs::write(file, text.replace(from, to)).unwrap();
    }

    /// The counts of the split D: how often each outcome was taken, and the notes about it.
    fn count(name: &str, write: impl Fn(&Path), log: &str) -> (BTreeMap<String, u64>, Vec<String>) {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("doubts-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("records")).unwrap();
        write(&folder.join("records"));
        let mut events = String::new();
        for (place, event) in log.split_whitespace().enumerate() {
            let (event, value) = event.split_once('=').unwrap_or((event, ""));
            let (activity, hour) = event.split_once('@').unwrap_or((event, ""));
            let (activity, case) = activity.split_once('/').unwrap_or((activity, "c"));
            let time = if hour.is_empty() {
                String::new()
            } else {
                format!("2026-03-01T{hour:0>2}:00:00Z")
            };
            let event = json!({"id": format!("e{place}"), "type": activity, "time": time, "attributes": [{"name": "w", "value": value.replace('_', " ")}], "relationships": [{"objectId": case}]});
            write!(events, "{}{event}", if place > 0 { "," } else { "" }).unwrap();
        }
        let objects = r#"{"id":"c","type":"case"},{"id":"d","type":"case"}"#;
        let log = format!(r#"{{"objects":[{objects}],"events":[{events}]}}"#);
        std::fs::write(folder.join("log"), log).unwrap();
        let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .current_dir(&folder)
            .args([
                "import-log",
                "log",
                "--records",
                "records",
                "--decision",
                "D",
                "w",
            ])
            .output()
            .unwrap();
        let said = String::from_utf8(done.stderr).unwrap();
        assert_eq!(said, "", "{name}");
        let found: Value = serde_json::from_slice(&done.stdout).unwrap();
        let shares = found["outcome_shares"]["D"].as_object().cloned();
        let taken = (shares.unwrap_or_default().into_iter())
            .map(|(label, share)| (label, share[0].as_u64().unwrap()))
            .collect();
        let notes = found["notes"].as_array().unwrap().iter();
        let notes = notes.map(|note| note.as_str().unwrap());
        let of_split = notes.filter_map(|note| note.strip_prefix("D: "));
        (taken, of_split.map(str::to_owned).collect())
    }

    fn outcome(label: &str, value: &str) -> Value {
        json!({"label": label, "test": {"input": "Result", "operator": "equal", "value": value}})
    }

    #[test]
    fn what_the_log_leaves_in_doubt_is_said() {
        let output = json!({"label": "Result"});
        let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
        for example in EXAMPLES {
            let write = |folder: &Path| {
                write_process(folder, example.flow, example.gives, &output, &outcomes);
            };
            let name = example.name;
            let (taken, notes) = count(name, write, example.log);
            let [yes, no] = example.taken.map(|number| number as u64);
            let expected = [("Yes".to_owned(), yes), ("No".to_owned(), no)];
            assert_eq!(taken, BTreeMap::from(expected), "{name}: {notes:?}");
            assert_eq!(notes.len(), example.notes.len(), "{name}: {notes:?}");
            for note in example.notes {
                let is_said = notes.iter().any(|found| found.contains(note));
                assert!(is_said, "{name} lacks '{note}': {notes:?}");
            }
        }
    }

    /// A way that no outcome names is no reason to doubt a value.
    #[test]
    fn a_way_is_judged_only_where_the_records_name_it() {
        let write = |folder: &Path| {
            let outcomes = [
                outcome("Yes", "ok"),
                outcome("No", "bad"),
                outcome("Late", "late"),
            ];
            write_process(
                folder,
                LOOP,
                "Check",
                &json!({"label": "Result"}),
                &outcomes,
            );
        };
        let (_, notes) = count("unnamed-way", write, "Check@1=ok Repair@2");
        assert_eq!(notes, Vec::<String>::new());
    }

    #[test]
    fn a_value_that_the_records_do_not_allow_is_no_outcome() {
        let outcomes = [
            outcome("Yes", "ok"),
            json!({"label": "No", "is_default": true}),
        ];
        let output = json!({"label": "Result", "allowed_values": ["ok", "bad"]});
        let log = "Check/c@1=OK Check/d@1=bad Check/c@2=ok Check/d@2=ok_ Check/d@3=OK";
        let run = |name: &str, output: &Value| {
            let write = |folder: &Path| write_process(folder, LOOP, "Check", output, &outcomes);
            count(name, write, log)
        };
        let (taken, notes) = run("not-allowed", &output);
        assert_eq!(
            taken,
            BTreeMap::from([("Yes".to_owned(), 1), ("No".to_owned(), 1)])
        );
        let expected = "3 events where w has a value that the records do not allow, left out of its shares: 'OK' (2), 'ok ' (1)";
        assert_eq!(notes, [expected]);

        // Where any value is allowed, the default outcome takes what is left, and that is said
        for (name, output) in [
            ("any-value", json!({"label": "Result"})),
            (
                "empty-list",
                json!({"label": "Result", "allowed_values": []}),
            ),
        ] {
            let (taken, notes) = run(name, &output);
            assert_eq!(
                taken,
                BTreeMap::from([("Yes".to_owned(), 1), ("No".to_owned(), 4)])
            );
            let expected = "2 cases where only the default outcome is left, because no test names the value: 'OK' (2), 'bad' (1), 'ok ' (1)";
            assert_eq!(notes, [expected]);
        }
    }

    #[test]
    fn a_note_names_ten_values_at_most() {
        let outcomes = [
            outcome("Yes", "ok"),
            json!({"label": "No", "is_default": true}),
        ];
        let write = |folder: &Path| {
            write_process(
                folder,
                LOOP,
                "Check",
                &json!({"label": "Result"}),
                &outcomes,
            );
        };
        let events = (1..=13).map(|n| format!("Check@{n}=v{n}"));
        let log = events.collect::<Vec<_>>().join(" ");
        let (_, notes) = count("many-values", write, &log);
        assert!(notes[0].ends_with("(1), 3 other values"), "{notes:?}");
    }

    #[test]
    fn a_range_holds_both_of_its_ends_and_nothing_beside() {
        let test = json!({"input": "Result", "operator": "between", "value": [5, 7]});
        let outcomes = [
            json!({"label": "In", "test": test}),
            json!({"label": "Out", "is_default": true}),
        ];
        let write = |folder: &Path| {
            write_process(
                folder,
                LOOP,
                "Check",
                &json!({"label": "Result"}),
                &outcomes,
            );
        };
        for (value, is_in) in [
            ("4.9", 0),
            ("5", 1),
            ("5.0", 1),
            ("6", 1),
            ("7", 1),
            ("7.0", 1),
            ("7.1", 0),
        ] {
            let (taken, _) = count("range", write, &format!("Check@1={value}"));
            assert_eq!(taken["In"], is_in, "{value}");
        }
        // These words are no numbers, so they can be compared with none
        for value in ["inf", "-Infinity", "nan"] {
            let (taken, notes) = count("range", write, &format!("Check@1={value}"));
            assert!(
                taken.is_empty() && notes[0].contains("no single outcome"),
                "{notes:?}"
            );
        }
    }

    /// Two activities have the name Fix. One is on the way around the split as well, so it never
    /// shows the split. The other one does only if the split leads to it.
    #[test]
    fn a_shared_name_is_open_only_where_one_of_its_activities_shows_the_split() {
        let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
        let flow = "start>Check Check>D,Fix,Check D>Fix,Stop Fix>end Stop>end";
        let run = |name: &str, after_stop: &str| {
            let write = |folder: &Path| {
                let output = json!({"label": "Result"});
                write_process(folder, flow, "Check", &output, &outcomes);
                let mut twin = entity("Other");
                twin["name"] = json!("Fix");
                let twin = record("Other", &twin, &["end"], "followed-by");
                std::fs::write(folder.join("Other.md"), twin).unwrap();
                let both = r#"urn:mif:end"},{"type":"has-element","target":"urn:mif:Other"#;
                change(folder, "whole", "urn:mif:end", both);
                change(folder, "Stop", "urn:mif:end", after_stop);
            };
            count(name, write, "Check@1=bad Fix@2 Check@3=bad").1
        };
        let notes = run("closed-name", "urn:mif:end");
        assert!(notes.len() == 1 && notes[0].contains(AGAIN), "{notes:?}");
        let notes = run("open-name", "urn:mif:Other");
        assert!(notes.len() == 2 && notes[1].contains(UNSURE), "{notes:?}");
    }

    /// A parallel split counts even if the process forgot to name it.
    #[test]
    fn a_fork_that_the_process_does_not_name_is_still_a_fork() {
        let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
        let flow = "start>Check Check>P P>A,D A>end D>Go,Stop Go>end Stop>end";
        let write = |folder: &Path| {
            let output = json!({"label": "Result"});
            write_process(folder, flow, "Check", &output, &outcomes);
            change(folder, "whole", "urn:mif:P\"", "urn:mif:A\"");
        };
        let (_, notes) = count("unnamed-fork", write, "Check@1=ok A@2");
        assert_eq!(notes, Vec::<String>::new());
    }
}
