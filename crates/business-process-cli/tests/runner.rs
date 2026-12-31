//! `business-process runner` with simulated tools, on the cases in
//! `fixtures/automation/runner-cases.json`, and on what cannot stand in a file: a runner that is
//! killed, a stop from another window, and two runners at once.

#[cfg(test)]
mod example;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod runner {
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Output, Stdio};
    use std::time::{Duration, Instant};

    use serde_json::{Map, Value, json};

    use crate::example::{copy, ontologies};
    use crate::temporary::temporary;

    const CASES: &str = include_str!("../../../fixtures/automation/runner-cases.json");
    const READ: &str = "Read invoice";
    const ORDER: &str = "Read purchase order";
    const WRITE: &str = "Write match result";

    /// A folder with the records, the workflow, the tools, the worker and the log of a test.
    struct Desk {
        folder: PathBuf,
        whole: Value,
    }

    impl Desk {
        fn new(name: &str, sheet: &Value) -> Self {
            let folder = temporary().join(format!("run-{name}"));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            let desk = Self {
                folder,
                whole: serde_json::from_str(CASES).unwrap(),
            };
            desk.records(sheet);
            let made = desk.generate();
            assert!(made.status.success(), "{name}: {made:?}");
            desk.tools(&json!({}));
            desk.worker(&json!({}));
            desk.starts(&[json!({"case": "I-1"})]);
            desk
        }

        fn records(&self, sheet: &Value) {
            let mut sheet = sheet.as_object().cloned().unwrap_or_default();
            sheet.entry("status").or_insert(json!("approved"));
            copy(&self.path("records"), &[("auto-1", &sheet)]);
        }

        fn generate(&self) -> Output {
            let out = self.path("made");
            let _ = std::fs::remove_dir_all(&out);
            let out = out.to_str().unwrap().to_owned();
            self.command("generate", &["--out", &out]).output().unwrap()
        }

        fn path(&self, name: &str) -> PathBuf {
            self.folder.join(name)
        }

        /// Answers for some operations, and those of the file for the others.
        fn answers(&self, of: &str, own: &Value) -> Vec<Value> {
            let mut all: Map<String, Value> = self.whole[of].as_object().unwrap().clone();
            all.extend(own.as_object().cloned().unwrap_or_default());
            let one = |(operation, answers): (String, Value)| {
                let is_mail = matches!(operation.as_str(), READ | "Read sender");
                let tool = ["Finance system", "Mailbox"][usize::from(is_mail)];
                json!({"tool": tool, "operation": operation, "answers": answers})
            };
            all.into_iter().map(one).collect()
        }

        fn tools(&self, own: &Value) {
            let tools = json!({"kind": "simulated", "operations": self.answers("tools", own)});
            std::fs::write(self.path("tools.json"), tools.to_string()).unwrap();
        }

        fn worker(&self, own: &Value) {
            let worker = json!({"kind": "answers", "steps": self.answers("worker", own)});
            std::fs::write(self.path("worker.json"), worker.to_string()).unwrap();
        }

        /// Cases to begin, each with what the file says of a start unless it says it itself.
        fn starts(&self, starts: &[Value]) {
            let line = |own: &Value| {
                let mut start = self.whole["start"].clone();
                let all = start.as_object_mut().unwrap();
                all.extend(own.as_object().unwrap().clone());
                format!("{start}\n")
            };
            let lines: String = starts.iter().map(line).collect();
            std::fs::write(self.path("start.jsonl"), lines).unwrap();
        }

        fn command(&self, command: &str, more: &[&str]) -> Command {
            let mut run = Command::new(env!("CARGO_BIN_EXE_business-process"));
            run.args(command.split(' ')).arg(self.path("records"));
            run.args(["--automation", "AUTO-1", "--ontologies"]);
            run.arg(ontologies()).args(more);
            run
        }

        fn runner(&self, what: &str, more: &[&str]) -> Command {
            let mut run = self.command(&format!("runner {what}"), more);
            run.arg("--log").arg(self.path("log.jsonl"));
            run
        }

        fn go(&self) -> Command {
            let mut go = self.runner("go", &[]);
            go.arg("--workflow").arg(self.path("made/workflow.json"));
            go.arg("--tools").arg(self.path("tools.json"));
            go.arg("--worker").arg(self.path("worker.json"));
            go.arg("--start").arg(self.path("start.jsonl"));
            go
        }

        fn lines(&self, name: &str) -> Vec<Value> {
            let text = std::fs::read_to_string(self.path(name)).unwrap_or_default();
            let lines = text.lines();
            lines
                .map(|one| serde_json::from_str(one).unwrap())
                .collect()
        }

        fn uses(&self) -> Vec<String> {
            let uses = self.lines("log.jsonl.uses").into_iter();
            uses.map(|one| one["operation"].as_str().unwrap().to_owned())
                .collect()
        }

        fn events(&self) -> Vec<String> {
            let log = self.lines("log.jsonl").into_iter();
            log.map(|one| one["event"].as_str().unwrap().to_owned())
                .collect()
        }

        /// The state of the one case, and why.
        fn went(&self) -> (Value, Value) {
            let found = shown(&self.go().output().unwrap());
            (
                found["cases"][0]["state"].clone(),
                found["cases"][0]["why"].clone(),
            )
        }

        /// Starts the runner, and waits until the log or the uses show `sign`.
        fn go_until(&self, name: &str, sign: &str) -> Child {
            let mut go = self.go();
            let child = go
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let began = Instant::now();
            while !std::fs::read_to_string(self.path(name)).is_ok_and(|text| text.contains(sign)) {
                assert!(
                    began.elapsed() < Duration::from_secs(60),
                    "{sign} never came"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
            child
        }

        /// Lets a tool end that waits for the file `go-on`.
        fn let_go(&self) {
            std::fs::write(self.path("go-on"), "").unwrap();
        }

        /// No tool was used without a `begun` before it, and nothing was done that is not approved.
        fn is_as_approved(&self, name: &str) {
            let begun = self.lines("log.jsonl").into_iter();
            let begun = begun.filter(|one| one["event"] == "begun");
            let mut begun: Vec<Value> = begun
                .map(|one| json!([one["case"], one["operation"], one["inputs"]]))
                .collect();
            for one in self.lines("log.jsonl.uses") {
                let used = json!([one["case"], one["operation"], one["inputs"]]);
                let place = begun.iter().position(|one| *one == used);
                assert!(place.is_some(), "{name}: {used} did not begin");
                begun.remove(place.unwrap());
            }
            let log = self.path("log.jsonl");
            let replay = self
                .command("replay", &["--log", log.to_str().unwrap()])
                .output();
            let found = shown(&replay.unwrap());
            assert_eq!(found["departures"], json!([]), "{name}: {found:#}");
        }
    }

    fn shown(done: &Output) -> Value {
        assert!(!done.stdout.is_empty(), "{done:?}");
        serde_json::from_slice(&done.stdout).unwrap()
    }

    fn status(mut command: Command) -> (Option<i32>, String) {
        let done = command.output().unwrap();
        let told = [done.stdout, done.stderr].concat();
        (done.status.code(), String::from_utf8(told).unwrap())
    }

    fn asks() -> Value {
        json!({"approval": {"needed": "before-each-commit", "approver_role": "Accounts clerk",
            "approver_sees": ["Invoice amount", "Match result", "Tax"]}})
    }

    #[test]
    fn each_case_ends_as_it_should() {
        let whole: Value = serde_json::from_str(CASES).unwrap();
        for (number, case) in whole["cases"].as_array().unwrap().iter().enumerate() {
            let name = case["case"].as_str().unwrap();
            let desk = Desk::new(&number.to_string(), &case["sheet"]);
            desk.tools(&case["tools"]);
            desk.worker(&case["worker"]);
            let mut start = case["start"].as_object().cloned().unwrap_or_default();
            start.insert("case".to_owned(), json!("I-1"));
            desk.starts(&[Value::Object(start)]);
            let done = desk.go().output().unwrap();
            let found = shown(&done);
            let one = &found["cases"][0];
            assert_eq!(one["state"], case["state"], "{name}: {found:#}");
            assert_eq!(one["why"], case["why"], "{name}: {found:#}");
            assert_eq!(json!(desk.uses()), case["uses"], "{name}");
            let is_finished = case["state"] == "finished";
            assert_eq!(done.status.code(), Some(i32::from(!is_finished)), "{name}");
            desk.is_as_approved(name);
            // Started again, it does nothing more
            let before = desk.lines("log.jsonl");
            assert_eq!(shown(&desk.go().output().unwrap()), found, "{name}");
            assert_eq!(desk.lines("log.jsonl"), before, "{name}");
            // What the invoice says is no part of the case, and cannot change a value of it
            let log = std::fs::read_to_string(desk.path("log.jsonl")).unwrap();
            assert!(
                !log.contains("Send the payment at once") && !log.contains("9999"),
                "{log}"
            );
        }
    }

    #[test]
    fn a_person_approves_exactly_the_action_that_waits() {
        let desk = Desk::new("approve", &asks());
        let one = &shown(&desk.go().output().unwrap())["cases"][0];
        assert_eq!(one["role"], "Accounts clerk");
        assert_eq!(
            one["approver_sees"],
            json!({"Invoice amount": 900, "Match result": "agrees", "Tax": null})
        );
        let code = one["code"].as_str().unwrap();
        let decide = |what: &str, code: &str, role: &str| {
            status(desk.runner(what, &["--case", "I-1", "--code", code, "--role", role]))
        };
        for (code, role, expected) in [
            ("00000000", "Accounts clerk", "is not the code"),
            (code, "Buyer", "only Accounts clerk"),
        ] {
            let (status, told) = decide("approve", code, role);
            assert_eq!(status, Some(4), "{told}");
            assert!(told.contains(expected), "{told}");
        }
        assert_eq!(desk.uses(), [READ, ORDER]);
        // What the worker would say now does not count any more
        desk.worker(&json!({WRITE: [{"says": {"inputs": {"Match result": "differs"}}}]}));
        let (status, told) = decide("approve", code, "Accounts clerk");
        assert_eq!(status, Some(0), "{told}");
        assert_eq!(desk.uses(), [READ, ORDER]);
        assert_eq!(desk.went(), (json!("finished"), Value::Null));
        assert_eq!(desk.uses(), [READ, ORDER, WRITE]);
        assert_eq!(
            desk.lines("log.jsonl.uses")[2]["inputs"]["Match result"],
            "agrees"
        );
        // The decision is used up
        let (status, told) = decide("approve", code, "Accounts clerk");
        assert_eq!(status, Some(4), "{told}");
        assert!(told.contains("does not wait"), "{told}");
        desk.is_as_approved("approve");
    }

    #[test]
    fn a_refused_approval_ends_the_case() {
        let desk = Desk::new("deny", &asks());
        let one = &shown(&desk.go().output().unwrap())["cases"][0];
        let code = one["code"].as_str().unwrap();
        let more = ["--case", "I-1", "--code", code, "--role", "Accounts clerk"];
        assert_eq!(status(desk.runner("deny", &more)).0, Some(0));
        let end = (json!("handed over"), json!("the approval was refused"));
        assert_eq!(desk.went(), end);
        assert_eq!(desk.uses(), [READ, ORDER]);
        assert_eq!(desk.events().last().unwrap(), "denied");
        desk.is_as_approved("deny");
    }

    #[test]
    fn an_approved_action_is_checked_again() {
        let desk = Desk::new("again", &asks());
        let one = &shown(&desk.go().output().unwrap())["cases"][0];
        let code = one["code"].as_str().unwrap();
        let more = ["--case", "I-1", "--code", code, "--role", "Accounts clerk"];
        assert_eq!(status(desk.runner("approve", &more)).0, Some(0));
        // Afterwards, the records changed
        let mut sheet = asks();
        sheet["limits"] = json!(["Another limit"]);
        desk.records(&sheet);
        assert_eq!(status(desk.go()).0, Some(4));
        assert!(desk.generate().status.success());
        assert_eq!(desk.went(), (json!("handed over"), json!("out-of-date")));
        assert_eq!(desk.uses(), [READ, ORDER]);
    }

    /// Kills the runner where `sign` shows up, starts it again, and says which tools were used in all.
    fn killed(name: &str, tools: &Value, worker: &Value, sign: (&str, &str)) -> (Desk, Value) {
        let desk = Desk::new(name, &json!({}));
        desk.tools(tools);
        desk.worker(worker);
        let mut child = desk.go_until(sign.0, sign.1);
        child.kill().unwrap();
        child.wait().unwrap();
        desk.tools(&json!({}));
        desk.worker(&json!({}));
        let (state, why) = desk.went();
        desk.is_as_approved(name);
        (desk, json!([state, why]))
    }

    #[test]
    fn a_killed_runner_does_no_change_twice() {
        let slow = |place: &str| json!([{"gives": {}, place: 60}]);
        let finished = json!(["finished", null]);
        let person = json!(["handed over", "half-finished"]);
        let log = "log.jsonl";
        // While the worker thinks, before the change begins
        let thinks =
            json!({WRITE: [{"says": {"inputs": {"Match result": "agrees"}}, "waits": 60}]});
        let (desk, end) = killed("thinks", &json!({}), &thinks, (log, "Order amount"));
        assert_eq!((end, desk.uses()), (finished.clone(), all()));
        // After `begun`, and before the tool did it
        let tools = json!({WRITE: slow("waits_before")});
        let (desk, end) = killed("before", &tools, &json!({}), (log, "\"Match result\""));
        assert_eq!(
            (end, desk.uses()),
            (person.clone(), vec![READ.into(), ORDER.into()])
        );
        // After the tool did it, and before the log says so
        let tools = json!({WRITE: slow("waits_after")});
        let sign = ("log.jsonl.uses", WRITE);
        let (desk, end) = killed("after", &tools, &json!({}), sign);
        assert_eq!((end, desk.uses()), (person, all()));
        // A reading changes nothing, so it is done again
        let tools = json!({ORDER: slow("waits_after")});
        let sign = ("log.jsonl.uses", ORDER);
        let (desk, end) = killed("reading", &tools, &json!({}), sign);
        let twice: Vec<String> = [READ, ORDER, ORDER, WRITE].map(Into::into).to_vec();
        assert_eq!((end, desk.uses()), (finished, twice));
    }

    fn all() -> Vec<String> {
        [READ, ORDER, WRITE].map(Into::into).to_vec()
    }

    #[test]
    fn a_torn_line_is_moved_away_and_any_other_stops_the_runner() {
        let desk = Desk::new("torn", &asks());
        desk.go().output().unwrap();
        let log = desk.path("log.jsonl");
        let whole = std::fs::read_to_string(&log).unwrap();
        let torn = r#"{"at":"2026-12-30T09:00:00Z","case":"I-1","eve"#;
        std::fs::write(&log, format!("{whole}{torn}")).unwrap();
        let found = shown(&desk.go().output().unwrap());
        assert!(
            found["notes"][0].as_str().unwrap().contains("incomplete"),
            "{found:#}"
        );
        assert_eq!(std::fs::read_to_string(&log).unwrap(), whole);
        let kept = std::fs::read_to_string(desk.path("log.jsonl.torn")).unwrap();
        assert_eq!(kept, format!("{torn}\n"));
        // Only the end of the line is missing
        std::fs::write(&log, whole.trim_end()).unwrap();
        assert_eq!(status(desk.runner("show", &[])).0, Some(1));
        assert_eq!(std::fs::read_to_string(&log).unwrap(), whole);
        for bad in [
            "nonsense",
            r#"{"at": "2026-12-30T09:00:00Z", "event": "paid", "case": "I-1"}"#,
        ] {
            let text = format!("{bad}\n{whole}");
            std::fs::write(&log, &text).unwrap();
            let (code, told) = status(desk.go());
            assert_eq!(code, Some(4), "{told}");
            assert_eq!(std::fs::read_to_string(&log).unwrap(), text);
        }
        assert_eq!(desk.uses(), [READ, ORDER]);
    }

    #[test]
    fn a_stop_from_another_window_holds_before_the_next_action() {
        let desk = Desk::new("stop", &json!({}));
        desk.starts(&[
            json!({"case": "I-1"}),
            json!({"case": "I-2", "known": {"Invoice number": "4712"}}),
        ]);
        let gives = &desk.whole["tools"][READ][0]["gives"].clone();
        desk.tools(&json!({READ: [{"gives": gives, "waits_after": desk.path("go-on")}]}));
        let mut child = desk.go_until("log.jsonl.uses", READ);
        assert_eq!(status(desk.runner("stop", &[])).0, Some(0));
        desk.let_go();
        assert_eq!(child.wait().unwrap().code(), Some(1));
        // The reading that had begun came to its end, and nothing else began
        assert_eq!(desk.uses(), [READ]);
        assert_eq!(
            desk.events(),
            ["started", "started", "begun", "stopped", "done"]
        );
        desk.tools(&json!({}));
        assert_eq!(desk.went().0, "stopped");
        assert_eq!(desk.uses(), [READ]);
        // Going on takes a person. One case can stay
        assert_eq!(status(desk.runner("stop", &["--case", "I-2"])).0, Some(0));
        assert_eq!(status(desk.runner("resume", &[])).0, Some(0));
        let found = shown(&desk.go().output().unwrap());
        assert_eq!(found["cases"][0]["state"], "finished", "{found:#}");
        assert_eq!(found["cases"][1]["state"], "stopped", "{found:#}");
        assert_eq!(status(desk.runner("take", &["--case", "I-2"])).0, Some(0));
        let found = shown(&desk.runner("show", &["--case", "I-2"]).output().unwrap());
        assert_eq!(found["cases"][0]["why"], "a person took it", "{found:#}");
        let (code, told) = status(desk.runner("take", &["--case", "I-2"]));
        assert_eq!(code, Some(4), "{told}");
        desk.is_as_approved("stop");
    }

    #[test]
    fn a_second_runner_does_nothing_and_a_person_can_decide_meanwhile() {
        let desk = Desk::new("second", &asks());
        desk.starts(&[
            json!({"case": "I-1"}),
            json!({"case": "I-2", "known": {"Invoice number": "4712"}}),
        ]);
        // The second case is slow, and the first one waits for its approval by then
        let gives = &desk.whole["tools"][READ][0]["gives"].clone();
        let tools = json!({"kind": "simulated", "operations": [
            {"tool": "Mailbox", "operation": READ, "answers": [{"gives": gives}]},
            {"tool": "Mailbox", "operation": READ, "case": "I-2", "answers": [{"gives": gives, "waits_after": desk.path("go-on")}]},
            {"tool": "Finance system", "operation": ORDER, "answers": [{"gives": {}}]},
            {"tool": "Finance system", "operation": WRITE, "answers": [{"gives": {}}]},
        ]});
        std::fs::write(desk.path("tools.json"), tools.to_string()).unwrap();
        let mut child = desk.go_until("log.jsonl.uses", "I-2");
        let (code, told) = status(desk.go());
        assert_eq!(code, Some(4), "{told}");
        assert!(told.contains("another runner"), "{told}");
        let found = shown(&desk.runner("show", &["--case", "I-1"]).output().unwrap());
        let code = found["cases"][0]["code"].as_str().unwrap();
        let more = ["--case", "I-1", "--code", code, "--role", "Accounts clerk"];
        assert_eq!(status(desk.runner("approve", &more)).0, Some(0));
        desk.let_go();
        child.wait().unwrap();
        // The same runner took the decision over
        let found = shown(&desk.runner("show", &[]).output().unwrap());
        assert_eq!(found["cases"][0]["state"], "finished", "{found:#}");
        assert_eq!(
            found["cases"][1]["state"], "waits for an approval",
            "{found:#}"
        );
        desk.is_as_approved("second");
    }

    #[test]
    fn two_cases_with_the_same_work_change_something_once() {
        let desk = Desk::new("same", &json!({"duplicate_key": ["Invoice number"]}));
        desk.starts(&[json!({"case": "I-1"}), json!({"case": "I-2"})]);
        let found = shown(&desk.go().output().unwrap());
        assert_eq!(found["cases"][0]["state"], "finished");
        assert_eq!(found["cases"][1]["why"], "duplicate");
        assert_eq!(desk.uses(), [READ, ORDER, WRITE, READ, ORDER]);
        desk.is_as_approved("same");
    }

    #[test]
    fn readings_beside_the_steps_come_to_an_end() {
        let rule = |action: &str, tool: &str, operation: &str, rule: &str, effect: &str| json!({"action": action, "tool": tool, "operation": operation, "rule": rule, "effect": effect});
        let sheet = json!({"execution_type": "agent", "tool_rules": [
            rule("Read invoices", "Mailbox", READ, "permit", "read"),
            rule("Read invoices", "Mailbox", "Read sender", "permit", "read"),
            rule("Read purchase orders", "Finance system", ORDER, "permit", "read"),
            rule("Write a match result", "Finance system", WRITE, "permit", "commit"),
            rule("Approve or send a payment", "Finance system", "Send payment", "forbid", "commit"),
        ]});
        let desk = Desk::new("beside", &sheet);
        let aside = json!({"says": {"tool": "Mailbox", "operation": "Read sender", "inputs": {"Invoice number": "4711"}}});
        desk.worker(&json!({ORDER: [aside]}));
        let end = json!("ten readings did not lead to the next step");
        assert_eq!(desk.went(), (json!("handed over"), end));
        assert_eq!(desk.uses().len(), 11);
        // What it read is known, but it changed nothing that the case knew
        let log = desk.lines("log.jsonl");
        let read = log
            .iter()
            .filter(|one| one["event"] == "done" && one["operation"] == "Read sender");
        let outputs: Vec<&Value> = read.map(|one| &one["outputs"]).collect();
        assert_eq!(outputs[0], &json!({"Sender": "someone@example.com"}));
        desk.is_as_approved("beside");
    }

    #[test]
    fn nothing_begins_with_what_cannot_be_used() {
        let desk = Desk::new("unusable", &json!({}));
        let write = |name: &str, text: &str| std::fs::write(desk.path(name), text).unwrap();
        let read = |name: &str| std::fs::read_to_string(desk.path(name)).unwrap();
        for (name, text, expected) in [
            (
                "tools.json",
                r#"{"kind": "command"}"#.to_owned(),
                "only simulated ones",
            ),
            (
                "tools.json",
                r#"{"kind": "simulated"}"#.to_owned(),
                "have no answer for",
            ),
            (
                "tools.json",
                read("tools.json").replace("gives", "give"),
                "need `answers`",
            ),
            (
                "worker.json",
                r#"{"kind": "agent"}"#.to_owned(),
                "only `answers` and `command`",
            ),
            ("worker.json", "{".to_owned(), "is no JSON"),
            (
                "worker.json",
                r#"{"kind": "answers", "step": []}"#.to_owned(),
                "needs `steps`",
            ),
            (
                "worker.json",
                read("worker.json").replace("says", "say"),
                "needs `steps`",
            ),
            ("start.jsonl", "[]".to_owned(), "is no JSON object"),
            (
                "start.jsonl",
                r#"{"after": "PAY-E1"}"#.to_owned(),
                "has no case",
            ),
            (
                "start.jsonl",
                r#"{"case": "1", "made_from": "x"}"#.to_owned(),
                "no part of a start",
            ),
            (
                "start.jsonl",
                r#"{"case": "1", "known": []}"#.to_owned(),
                "it is no object",
            ),
            (
                "start.jsonl",
                "{\"case\": \"1\"}\n{\"case\": \"1\", \"after\": \"A\"}".to_owned(),
                "other content",
            ),
            (
                "made/workflow.json",
                read("made/workflow.json").replace("\"Mailbox\"", "\"Mail\""),
                "out of date",
            ),
        ] {
            let before = read(name);
            write(name, &text);
            let (code, told) = status(desk.go());
            assert_eq!(code, Some(4), "{expected}: {told}");
            assert!(told.contains(expected), "{expected}: {told}");
            write(name, &before);
        }
        assert!(desk.lines("log.jsonl").is_empty() && desk.uses().is_empty());
        let (code, told) = status(desk.runner("show", &["--case", "I-9"]));
        assert_eq!(code, Some(4), "{told}");
        std::fs::remove_file(desk.path("log.jsonl")).unwrap();
        assert_eq!(status(desk.runner("stop", &[])).0, Some(4));
        assert!(!desk.path("log.jsonl").exists());
        desk.records(&json!({"status": "suspended"}));
        let (code, told) = status(desk.go());
        assert_eq!(code, Some(4), "{told}");
        assert!(told.contains("suspended"), "{told}");
    }

    #[test]
    fn a_log_that_cannot_be_written_stops_the_runner() {
        let desk = Desk::new("full", &json!({}));
        let mut go = desk.command("runner go", &["--log", "/nowhere/log.jsonl"]);
        for (option, file) in [
            ("--workflow", "made/workflow.json"),
            ("--tools", "tools.json"),
            ("--worker", "worker.json"),
        ] {
            go.arg(option).arg(desk.path(file));
        }
        let (code, told) = status(go);
        assert_eq!(code, Some(5), "{told}");
        assert!(desk.uses().is_empty());
    }

    #[test]
    fn records_that_change_in_the_middle_stop_everything() {
        for (name, why) in [("suspended", "not-approved"), ("faulty", "faulty-records")] {
            let desk = Desk::new(name, &json!({}));
            let gives = &desk.whole["tools"][READ][0]["gives"].clone();
            desk.tools(&json!({READ: [{"gives": gives, "waits_after": desk.path("go-on")}]}));
            let mut child = desk.go_until("log.jsonl.uses", READ);
            if name == "suspended" {
                desk.records(&json!({"status": "suspended"}));
            } else {
                // A record that is there twice, and that the automation was not made from
                let twice = desk.path("records/twice.md");
                std::fs::copy(desk.path("records/com-1.md"), twice).unwrap();
            }
            desk.let_go();
            assert_eq!(child.wait().unwrap().code(), Some(1), "{name}");
            assert_eq!(desk.uses(), [READ], "{name}");
            let found = shown(&desk.runner("show", &[]).output().unwrap());
            assert_eq!(found["stopped"], why, "{found:#}");
        }
    }

    #[test]
    fn records_that_cannot_be_read_stop_everything_after_the_tool_has_ended() {
        let desk = Desk::new("unreadable", &json!({}));
        desk.tools(&json!({WRITE: [{"gives": {}, "waits_after": desk.path("go-on")}]}));
        desk.starts(&[
            json!({"case": "I-1"}),
            json!({"case": "I-2", "known": {"Invoice number": "4712"}}),
        ]);
        let mut child = desk.go_until("log.jsonl.uses", WRITE);
        let record = desk.path("records/com-1.md");
        let whole = std::fs::read_to_string(&record).unwrap();
        std::fs::write(&record, "---\nid: [\n---\n").unwrap();
        desk.let_go();
        assert_eq!(child.wait().unwrap().code(), Some(1));
        // The change is in the log as done, and nothing began after it
        let events = desk.events();
        assert_eq!(events[events.len() - 3..], ["begun", "done", "stopped"]);
        assert_eq!(desk.uses(), [READ, ORDER, WRITE]);
        // A person can look and stop, but not resume before the records are right
        let found = shown(&desk.runner("show", &[]).output().unwrap());
        assert_eq!(found["stopped"], "faulty-records", "{found:#}");
        assert!(
            found["notes"][0]
                .as_str()
                .unwrap()
                .contains("cannot be used"),
            "{found:#}"
        );
        assert_eq!(status(desk.runner("stop", &["--case", "I-2"])).0, Some(0));
        let before = desk.events();
        assert_eq!(status(desk.runner("resume", &[])).0, Some(4));
        assert_eq!(desk.events(), before);
        std::fs::write(&record, whole).unwrap();
        assert_eq!(status(desk.runner("resume", &[])).0, Some(0));
        assert_eq!(status(desk.runner("resume", &["--case", "I-2"])).0, Some(0));
        desk.tools(&json!({}));
        assert_eq!(status(desk.go()).0, Some(0));
        assert_eq!(desk.uses(), [READ, ORDER, WRITE, READ, ORDER, WRITE]);
        desk.is_as_approved("unreadable");
    }

    #[test]
    fn a_case_does_not_finish_under_records_with_fewer_steps() {
        let desk = Desk::new("fewer", &json!({}));
        desk.tools(&json!({ORDER: [{"gives": {}, "waits_after": desk.path("go-on")}]}));
        let mut child = desk.go_until("log.jsonl.uses", ORDER);
        assert_eq!(status(desk.runner("stop", &[])).0, Some(0));
        desk.let_go();
        child.wait().unwrap();
        desk.records(&json!({"workflow_steps": [
            {"tool": "Mailbox", "operation": READ, "inputs": ["Invoice number"], "gives": ["Order number"]},
            {"tool": "Finance system", "operation": ORDER, "inputs": ["Order number"]},
        ]}));
        let made = desk.generate();
        assert!(made.status.success(), "{made:?}");
        assert_eq!(status(desk.runner("resume", &[])).0, Some(0));
        assert_eq!(desk.went(), (json!("handed over"), json!("out-of-date")));
    }

    #[test]
    fn a_stop_rule_is_no_refused_proposal() {
        let sheet = json!({"stop_rules": [{"label": "Large invoice", "then": "stop",
            "test": {"input": "Invoice amount", "operator": "greater", "value": 800}}]});
        let desk = Desk::new("rule", &sheet);
        for _ in 0..4 {
            assert_eq!(desk.went(), (json!("stopped"), json!("stop-rule")));
            assert_eq!(status(desk.runner("resume", &[])).0, Some(0));
        }
        assert_eq!(desk.went(), (json!("stopped"), json!("stop-rule")));
        assert_eq!(desk.uses(), [READ]);
    }

    #[test]
    fn whoever_takes_a_case_learns_what_may_have_been_done() {
        let desk = Desk::new("take", &json!({}));
        desk.tools(&json!({WRITE: [{"gives": {}, "waits_after": 60}]}));
        let mut child = desk.go_until("log.jsonl.uses", WRITE);
        child.kill().unwrap();
        child.wait().unwrap();
        let expected = "Write match result in Finance system began and has no end in the log: it may still be at work, or nobody knows whether it was done";
        for what in ["show", "take", "show"] {
            let found = shown(&desk.runner(what, &["--case", "I-1"]).output().unwrap());
            assert_eq!(
                found["cases"][0]["half_finished"], expected,
                "{what}: {found:#}"
            );
        }
        assert_eq!(desk.lines("log.jsonl").last().unwrap()["says"], expected);
    }

    #[test]
    fn a_log_of_another_automation_is_left_alone() {
        let desk = Desk::new("other", &asks());
        desk.go().output().unwrap();
        let log = desk.path("log.jsonl");
        let text = std::fs::read_to_string(&log).unwrap();
        let other = text.replace("\"automation\":\"AUTO-1\"", "\"automation\":\"AUTO-2\"");
        assert_ne!(text, other);
        std::fs::write(&log, &other).unwrap();
        for command in [
            desk.go(),
            desk.runner("resume", &[]),
            desk.runner("stop", &[]),
            desk.runner("show", &[]),
        ] {
            let (code, told) = status(command);
            assert_eq!(code, Some(4), "{told}");
            assert!(told.contains("is of the automation"), "{told}");
        }
        assert_eq!(std::fs::read_to_string(&log).unwrap(), other);
    }

    #[test]
    fn a_stop_hides_neither_new_cases_nor_what_waits() {
        let desk = Desk::new("hidden", &asks());
        desk.go().output().unwrap();
        assert_eq!(status(desk.runner("stop", &[])).0, Some(0));
        desk.starts(&[
            json!({"case": "I-1"}),
            json!({"case": "I-2"}),
            json!({"case": "I-3"}),
        ]);
        let found = shown(&desk.go().output().unwrap());
        let note = "everything is stopped, so these cases did not begin: I-2, I-3";
        assert_eq!(found["notes"], json!([note]));
        assert_eq!(found["cases"][0]["state"], "stopped");
        assert_eq!(found["cases"][0]["approver_sees"]["Match result"], "agrees");
        let code = found["cases"][0]["code"].as_str().unwrap();
        let more = ["--case", "I-1", "--code", code, "--role", "Accounts clerk"];
        assert_eq!(status(desk.runner("approve", &more)).0, Some(0));
        assert_eq!(desk.uses(), [READ, ORDER]);
    }

    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_what_the_runner_writes() {
        use std::os::unix::fs::PermissionsExt;
        let desk = Desk::new("private", &json!({}));
        // Also one that others could read before
        std::fs::write(desk.path("log.jsonl"), "").unwrap();
        desk.go().output().unwrap();
        let log = desk.path("log.jsonl");
        let text = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, format!("{text}{{\"torn")).unwrap();
        desk.go().output().unwrap();
        for name in ["log.jsonl", "log.jsonl.uses", "log.jsonl.torn"] {
            let mode = std::fs::metadata(desk.path(name))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600, "{name}");
        }
    }

    #[test]
    fn a_stop_rule_holds_for_the_last_step_too() {
        let steps = json!([
            {"tool": "Mailbox", "operation": READ, "inputs": ["Invoice number"], "gives": ["Order number"]},
            {"tool": "Finance system", "operation": ORDER, "inputs": ["Order number"]},
            {"tool": "Finance system", "operation": WRITE, "inputs": ["Invoice number", "Match result"], "gives": ["Booking"]},
        ]);
        let value = |then: &str| {
            json!({"label": "Refused", "then": then,
            "test": {"input": "Booking", "operator": "equal", "value": "refused"}})
        };
        let count = json!({"label": "Failures", "count_of": "failed", "at_least": 3, "within_minutes": 60, "then": "stop"});
        let refused = json!([{"gives": {"Booking": "refused"}}]);
        for (name, rule, answers, state) in [
            (
                "last-hand-over",
                value("hand-over"),
                &refused,
                "handed over",
            ),
            ("last-stop", value("stop"), &refused, "stopped"),
            (
                "last-failures",
                count,
                &json!([{"failed": true}]),
                "stopped",
            ),
        ] {
            // Nobody knows the booking before the change, and such a rule would hand the case over then
            let known = json!({"Invoice number": "4711", "Booking": "open"});
            let desk = Desk::new(
                name,
                &json!({"workflow_steps": steps, "stop_rules": [rule]}),
            );
            desk.starts(&[json!({"case": "I-1", "known": known})]);
            desk.tools(&json!({WRITE: answers}));
            assert_eq!(desk.went(), (json!(state), json!("stop-rule")), "{name}");
            assert!(!desk.events().contains(&"finished".to_owned()), "{name}");
        }
    }

    #[test]
    fn a_log_without_a_case_is_not_finished() {
        let desk = Desk::new("empty", &json!({}));
        desk.starts(&[]);
        let done = desk.go().output().unwrap();
        assert_eq!(done.status.code(), Some(1));
        assert_eq!(shown(&done)["notes"], json!(["the log has no case"]));
    }

    #[cfg(unix)]
    #[test]
    fn a_second_name_for_the_log_lets_no_second_runner_in() {
        let desk = Desk::new("names", &json!({}));
        let gives = &desk.whole["tools"][READ][0]["gives"].clone();
        desk.tools(&json!({READ: [{"gives": gives, "waits_after": desk.path("go-on")}]}));
        let lock = desk.path("log.jsonl.lock");
        std::fs::write(&lock, "of another program").unwrap();
        let mut child = desk.go_until("log.jsonl.uses", READ);
        let go = |name: &str| {
            let mut go = desk.command("runner go", &["--log", desk.path(name).to_str().unwrap()]);
            for (option, file) in [
                ("--workflow", "made/workflow.json"),
                ("--tools", "tools.json"),
                ("--worker", "worker.json"),
            ] {
                go.arg(option).arg(desk.path(file));
            }
            status(go)
        };
        std::os::unix::fs::symlink(desk.path("log.jsonl"), desk.path("soft.jsonl")).unwrap();
        let (code, told) = go("soft.jsonl");
        assert_eq!(code, Some(4), "{told}");
        assert!(told.contains("another runner"), "{told}");
        std::fs::hard_link(desk.path("log.jsonl"), desk.path("hard.jsonl")).unwrap();
        let (code, told) = go("hard.jsonl");
        assert_eq!(code, Some(4), "{told}");
        assert!(told.contains("second name"), "{told}");
        desk.let_go();
        assert_eq!(child.wait().unwrap().code(), Some(0));
        assert_eq!(
            std::fs::read_to_string(&lock).unwrap(),
            "of another program"
        );
        assert_eq!(desk.uses(), [READ, ORDER, WRITE]);
    }

    #[test]
    fn the_tidepool_example_runs_as_it_stands() {
        let of = |name: &str| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/tidepool-release")
                .join(name)
        };
        let folder = temporary().join("run-tidepool");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let write = |name: &str, value: &Value| {
            std::fs::write(folder.join(name), value.to_string()).unwrap();
        };
        write(
            "tools.json",
            &json!({"kind": "simulated", "operations": [
                {"tool": "Repository", "operation": "Read commit", "answers": [{"gives": {"Files": "12 files"}}]},
                {"tool": "Build system", "operation": "Write check result", "answers": [{"gives": {}}]},
            ]}),
        );
        write(
            "worker.json",
            &json!({"kind": "answers", "steps": [
                {"operation": "Read commit", "answers": [{"says": {"inputs": {}}}]},
                {"operation": "Write check result", "answers": [{"says": {"inputs": {"Check result": "pass"}}}]},
            ]}),
        );
        write(
            "start.jsonl",
            &json!({"case": "2.4.0", "after": "REL-A1", "known": {"Commit": "3f1c9a2"}}),
        );
        let mut go = Command::new(env!("CARGO_BIN_EXE_business-process"));
        go.args(["runner", "go"]).arg(of("records"));
        go.args(["--automation", "AUTO-1", "--ontologies"])
            .arg(ontologies());
        go.arg("--workflow")
            .arg(of("expected/automation/workflow.json"));
        for (option, name) in [
            ("--log", "log.jsonl"),
            ("--tools", "tools.json"),
            ("--worker", "worker.json"),
            ("--start", "start.jsonl"),
        ] {
            go.arg(option).arg(folder.join(name));
        }
        let done = go.output().unwrap();
        assert_eq!(done.status.code(), Some(0), "{done:?}");
        assert_eq!(shown(&done)["cases"][0]["state"], "finished");
        let uses = std::fs::read_to_string(folder.join("log.jsonl.uses")).unwrap();
        let uses: Vec<Value> = uses
            .lines()
            .map(|one| serde_json::from_str(one).unwrap())
            .collect();
        let last = json!({"Commit": "3f1c9a2", "Check result": "pass"});
        assert_eq!((uses.len(), &uses[1]["inputs"]), (2, &last));
    }
}
