//! What `business-process import-log` says about a decision that the log leaves in doubt. The first
//! examples come from an independent count that was made from the documentation alone.

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod import_log_doubts {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;
    use std::path::Path;
    use std::process::Command;

    use serde_json::{Value, json};

    use crate::temporary::temporary;

    const ONTOLOGIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.mif/ontologies");

    const UNSURE: &str = "1 event where the log does not show whether the decision was made";
    const AGAIN: &str = "1 event whose value was given again before the decision";

    const LOOP: &str = "start>Check Check>D D>Go,Repair Repair>Check Go>end";

    /// The examples, which the Python tests read as well. In each, one case went through one process:
    ///
    /// - `flow`: each step and those after it. A step that starts with a small letter is an event, `D`
    ///   and `D…` are exclusive splits, `P…` parallel ones, and `J…` parallel joins.
    /// - `gives`: the step that gives the value, or several.
    /// - `log`: each event as `Activity@hour=value`, in the order of the log. Both ends can be left out.
    /// - `taken`: how often the two ways of the split D were taken. The value `ok` leads to the first.
    /// - `notes`: all that has to be said about the split.
    const EXAMPLES: &str = include_str!("../../../fixtures/event-logs/doubts.json");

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

    /// Writes the records and the log, and runs the import. With an answer, it also gives the record.
    fn import(
        name: &str,
        write: impl Fn(&Path),
        log: &str,
        options: &[&str],
    ) -> Result<(Value, String), String> {
        let folder = temporary().join(format!("doubts-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("records")).unwrap();
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        // A bundle of its own, or the records of all tests would count as one set
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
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
        let run = |arguments: &[&str]| {
            let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
                .current_dir(&folder)
                .args(arguments)
                .output()
                .unwrap();
            let text = |bytes| String::from_utf8(bytes).unwrap();
            (text(done.stdout), text(done.stderr))
        };
        let all = "import-log log --records records --decision D w --out run.md --id RUN";
        let all: Vec<&str> = all.split(' ').chain(options.iter().copied()).collect();
        let (out, err) = run(&all);
        if !err.is_empty() {
            assert!(!folder.join("run.md").exists());
            return Err(err);
        }
        // Its counts fit together, and fit the process
        let record = std::fs::read_to_string(folder.join("run.md")).unwrap();
        std::fs::rename(folder.join("run.md"), folder.join("records/run.md")).unwrap();
        let (checked, _) = run(&["check", "--ontologies", ONTOLOGIES, "records"]);
        // The sketch names no ontology, so the run names none. The Python tests check the same runs with one
        let of_run = checked.lines().filter(|line| line.contains("run.md: "));
        let of_run: Vec<_> = of_run
            .filter(|line| !line.ends_with("ontology nothing is not loaded"))
            .collect();
        assert!(checked.contains("records"), "{checked}");
        assert!(of_run.is_empty(), "{of_run:?}");
        Ok((serde_json::from_str(&out).unwrap(), record))
    }

    /// The counts of the split D: how often each outcome was taken, and the notes about it.
    fn count(name: &str, write: impl Fn(&Path), log: &str) -> (BTreeMap<String, u64>, Vec<String>) {
        let (found, _) = import(name, write, log, &[]).unwrap();
        let outcomes = found["decision_counts"]["D"].as_object().unwrap();
        let taken = (outcomes.iter())
            .map(|(label, counts)| (label.clone(), counts[0].as_u64().unwrap()))
            .collect::<BTreeMap<String, u64>>();
        // What was decided and what is unclear add up
        let sum = taken.values().sum::<u64>() + found["unclear_counts"]["D"].as_u64().unwrap();
        assert!(
            outcomes.values().all(|counts| counts[1] == sum),
            "{found:#}"
        );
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
        let examples: Vec<Value> = serde_json::from_str(EXAMPLES).unwrap();
        let mut wrong = Vec::new();
        for example in &examples {
            let [name, flow, gives, log] =
                ["name", "flow", "gives", "log"].map(|part| example[part].as_str().unwrap());
            let write = |folder: &Path| write_process(folder, flow, gives, &output, &outcomes);
            let (taken, notes) = count(name, write, log);
            let notes: Vec<String> = notes.iter().map(|note| format!("D: {note}")).collect();
            let expected = json!({"Yes": example["taken"][0], "No": example["taken"][1]});
            if json!(notes) != example["notes"] || json!(taken) != expected {
                wrong.push(format!("{name}: {taken:?} {notes:#?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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
        let expected = "3 events where w has a value that the records do not allow, counted as unclear: 'OK' (2), 'ok ' (1)";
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
                taken.values().sum::<u64>() == 0 && notes[0].contains("no single outcome"),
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

    fn write_loop(folder: &Path) {
        let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
        write_process(
            folder,
            LOOP,
            "Check",
            &json!({"label": "Result"}),
            &outcomes,
        );
    }

    #[test]
    fn an_activity_has_the_names_of_its_list_in_the_log() {
        let write = |folder: &Path| {
            write_loop(folder);
            let named = r#""log_names":["lint","test","lint"],"name":"Check""#;
            change(folder, "Check", r#""name":"Check""#, named);
        };
        // A name that is listed twice is still one. With a list, the own name of the activity is no name in the log
        let log = "lint/c@1=bad Repair/c@2 test/c@3=ok Go/c@4 Check/d@5=ok test/d@6=ok";
        let without = ["--without", "Check", "Go", "--without", "lint", "test"];
        let (found, _) = import("names", write, log, &without).unwrap();
        let counts = json!({"Check": 3, "Go": 1, "Repair": 1});
        assert_eq!(found["activity_counts"], counts);
        assert_eq!(found["events_by_activity"]["test"], 2);
        assert_eq!(found["unmatched_activities"], json!(["Check"]));
        assert_eq!(
            found["decision_counts"]["D"],
            json!({"Yes": [2, 3], "No": [1, 3]})
        );
        // After --without, the name in the record stands for all names of its list
        let lacks = json!([
            {"activity": "Check", "missing": "Go", "cases": ["d"], "of": 2},
            {"activity": "lint", "missing": "test", "cases": [], "of": 1},
        ]);
        assert_eq!(found["without"], lacks);
        assert_eq!(found["notes"], json!([]));
    }

    #[test]
    fn activities_with_one_name_are_not_counted() {
        let write = |folder: &Path| {
            write_loop(folder);
            change(folder, "Repair", r#""name":"Repair""#, r#""name":"Go""#);
        };
        let (found, _) = import("one-name", write, "Check@1=ok Go@2 Check/d@3=ok", &[]).unwrap();
        assert_eq!(found["activity_counts"], json!({"Check": 2}));
        let note =
            "the name 'Go' belongs to several activities, so these are not counted: Repair, Go";
        assert_eq!(found["notes"], json!([note]));
    }

    #[test]
    fn a_person_states_the_version_that_the_runs_followed() {
        let write = |version: &'static str| {
            move |folder: &Path| {
                write_loop(folder);
                let named = format!(r#""definition_version":{version},"name":"All of it""#);
                change(folder, "whole", r#""name":"All of it""#, &named);
            }
        };
        let log = "Check@1=ok Go@2 Check/d@3=ok";
        let (_, record) = import("no-version", write("\"1.10\""), log, &[]).unwrap();
        assert!(!record.contains("definition_version"), "{record}");
        for (version, is_older) in [("1.10", false), ("1.9", true)] {
            let option = ["--definition-version", version];
            let (found, record) = import("version", write("\"1.10\""), log, &option).unwrap();
            let line = format!("\n  definition_version: \"{version}\"\n");
            assert!(record.contains(&line), "{record}");
            let notes = found["notes"].as_array().unwrap();
            assert_eq!(notes.len(), usize::from(is_older), "{notes:?}");
        }
        for (held, version) in [
            ("\"1.10\"", "1.11"),
            ("null", "1"),
            ("null", "nothing"),
            ("\"1.10\"", ""),
        ] {
            let option = ["--definition-version", version];
            let error = import("wrong-version", write(held), log, &option).unwrap_err();
            assert!(error.contains("cannot have followed version"), "{error}");
        }
    }

    #[test]
    fn an_outcome_can_name_its_step_by_address() {
        let write = |folder: &Path| {
            write_loop(folder);
            change(folder, "Repair", r#""entity_id":"Repair","#, "");
            let address = r#""target_id":"URN:MIF:Repair""#;
            change(folder, "D", r#""target_id":"Repair""#, address);
        };
        let (taken, notes) = count("address", write, "Check@1=ok Repair@2");
        assert_eq!(taken["Yes"], 1);
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].contains("the way of another outcome"), "{notes:?}");
    }

    /// An exception of a step, handled by another one.
    fn write_exception(folder: &Path, of: &str, by: &str) {
        let id = format!("{of}-fails");
        let entity = json!({"entity_type": "process-exception", "entity_id": id});
        let links = json!([
            {"type": "exception-of", "target": format!("urn:mif:{of}")},
            {"type": "handled-by-activity", "target": format!("urn:mif:{by}")},
        ]);
        let front = json!({"id": id, "entity": entity, "relationships": links});
        std::fs::write(
            folder.join(format!("{id}.md")),
            format!("---\n{front}\n---\n"),
        )
        .unwrap();
    }

    #[test]
    fn a_way_ends_where_all_ways_meet() {
        // The exception of the repair leads back into one of the two ways
        let write = |flow: &'static str, gives: &'static str| {
            move |folder: &Path| {
                let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
                write_process(folder, flow, gives, &json!({"label": "Result"}), &outcomes);
                write_exception(folder, "Repair", "A");
            }
        };
        let two = "start>P P>A,B A>J B>J J>D D>Go,Repair Go>end Repair>end";
        for log in ["A@1=ok B@2=ok Go@3", "B@1=ok A@2=ok Go@3"] {
            let (taken, notes) = count("exception-to-one", write(two, "A B"), log);
            assert_eq!(taken["Yes"], 1, "{log}: {notes:?}");
            assert!(
                notes[0].contains("was given again before the decision"),
                "{notes:?}"
            );
        }
        let before = "start>Check Check>P P>A,B A>J B>J J>D D>Go,Repair Go>end Repair>end";
        let log = "Check@1=ok B@2 A@3 Go@4";
        let (taken, notes) = count("exception-to-way", write(before, "Check"), log);
        assert_eq!((taken["Yes"], notes), (1, Vec::new()));
    }

    #[test]
    fn an_exception_does_not_change_where_ways_meet() {
        // One exception leads out of a way to the end, and the other one into the other way
        let write = |folder: &Path| {
            let flow = "start>P P>A,B A>J B>J J>D D>Go,Repair Go>end Repair>end Quit>last";
            let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
            write_process(folder, flow, "A B", &json!({"label": "Result"}), &outcomes);
            write_exception(folder, "A", "Quit");
            write_exception(folder, "Repair", "B");
        };
        for log in ["A@1=ok B@2=ok Go@3", "B@1=ok A@2=ok Go@3"] {
            let (taken, notes) = count("exceptions-out-and-in", write, log);
            assert_eq!(taken["Yes"], 1, "{log}: {notes:?}");
        }
    }

    #[test]
    fn a_way_does_not_go_on_through_its_own_fork() {
        // The exception of A leads back before the fork, and so to B as well
        let write = |folder: &Path| {
            let flow = "start>Plan Plan>P P>A,B A>J B>J J>D D>Go,Plan Go>end";
            let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
            write_process(folder, flow, "A B", &json!({"label": "Result"}), &outcomes);
            write_exception(folder, "A", "Plan");
        };
        let (taken, notes) = count("through-the-fork", write, "B@1=ok A@2=ok Go@3");
        assert_eq!(taken["Yes"], 1, "{notes:?}");
    }

    #[test]
    fn the_two_values_do_not_make_themselves_unsure() {
        // Only the exception leads to A again, and nothing leads to B
        let write = |folder: &Path| {
            let flow = "start>P P>A,B A>J B>J J>D D>Go,Repair Go>end Repair>end";
            let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
            write_process(folder, flow, "A B", &json!({"label": "Result"}), &outcomes);
            write_exception(folder, "Repair", "A");
        };
        let again =
            "1 event whose value was given again before the decision, so only the last one counts";
        let unsure = "1 event where the log does not show whether the decision was made before the value was given again";
        let (_, notes) = count("own-moment", write, "A@1=ok B@2=ok Go@3");
        assert_eq!(notes, [again]);
        // Another event of the same name and moment does leave it open
        let (_, notes) = count("other-at-the-moment", write, "A@1 A@1=ok B@2=ok Go@3");
        assert_eq!(notes[1..], [again, unsure]);
    }

    #[test]
    fn the_split_is_reached_from_one_activity_with_the_name() {
        let write = |folder: &Path| {
            let flow = "start>C C>P P>A,B A>J B>J J>D D>Go,Stop Go>end Stop>end";
            let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
            write_process(folder, flow, "C A", &json!({"label": "Result"}), &outcomes);
            change(folder, "A", r#""name":"A""#, r#""name":"C""#);
        };
        let (taken, notes) = count("one-of-a-name", write, "C@1=ok B@2 C@3=ok");
        assert_eq!(taken["Yes"], 1);
        assert!(
            !notes
                .iter()
                .any(|note| note.contains("came to the decision")),
            "{notes:?}"
        );
    }

    #[test]
    fn an_activity_without_an_id_is_named_as_not_counted() {
        let write = |folder: &Path| {
            write_loop(folder);
            for step in ["Go", "Repair"] {
                change(folder, step, &format!(r#""entity_id":"{step}","#), "");
            }
            change(folder, "Repair", r#""name":"Repair""#, r#""name":"Go""#);
            change(
                folder,
                "D",
                r#""target_id":"Go""#,
                r#""target_id":"urn:mif:Go""#,
            );
            change(
                folder,
                "D",
                r#""target_id":"Repair""#,
                r#""target_id":"urn:mif:Repair""#,
            );
        };
        let log = "Check@1=ok Go@2 Check/d@3=ok Go/d@4";
        let (found, _) = import("no-id", write, log, &[]).unwrap();
        assert_eq!(found["activity_counts"], json!({"Check": 2}));
        let notes = json!([
            "the name 'Go' belongs to several activities, so these are not counted: Go, Go",
            "activities without an entity_id, which are not counted: Go, Go",
        ]);
        assert_eq!(found["notes"], notes);
    }

    #[test]
    fn a_shared_name_allows_what_one_of_its_activities_allows() {
        let write = |folder: &Path| {
            let flow = "start>A A>B B>D D>Go,Stop Go>end Stop>end";
            let output = json!({"label": "Result", "allowed_values": ["ok", "bad"]});
            let outcomes = [outcome("Yes", "ok"), outcome("No", "bad")];
            write_process(folder, flow, "A B", &output, &outcomes);
            change(folder, "B", r#""name":"B""#, r#""name":"A""#);
        };
        let (_, notes) = count("allowed", write, "A@1=odd");
        assert!(notes[0].contains("the records do not allow"), "{notes:?}");
        // B allows any value now, so the event may be right
        let free = |folder: &Path| {
            write(folder);
            change(folder, "B", r#","allowed_values":["ok","bad"]"#, "");
        };
        let (_, notes) = count("allowed-by-one", free, "A@1=odd");
        assert!(
            notes[0].contains("stands for no single outcome"),
            "{notes:?}"
        );
    }
}
