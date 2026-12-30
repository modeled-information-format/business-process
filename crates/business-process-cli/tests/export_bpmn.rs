//! `business-process export-bpmn` against BPMN and loss reports that were written by hand.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod export_bpmn {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::Value;

    use crate::sketch;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn read(name: &str) -> String {
        std::fs::read_to_string(root().join("fixtures").join(name)).unwrap()
    }

    fn new_file(name: &str) -> PathBuf {
        let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.bpmn"));
        let _ = std::fs::remove_file(&file);
        file
    }

    fn run(folder: &Path, out: &Path, more: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.arg("export-bpmn").arg(folder).arg("--out").arg(out);
        command.args(more).output().unwrap()
    }

    fn sketched(name: &str, whole: &str, is_turned: bool) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bpmn-{name}"));
        let whole: Value = serde_json::from_str(&read(whole)).unwrap();
        sketch::write(&folder, whole["records"].as_object().unwrap(), is_turned);
        folder
    }

    /// The part of the file that says what the process is, without the drawing.
    fn process(text: &str) -> &str {
        let start = text.find("  <bpmn:collaboration").unwrap();
        let end = "</bpmn:process>\n";
        &text[start..text.find(end).unwrap() + end.len()]
    }

    fn assert_made(name: &str, folder: &Path, expected: &str, more: &[&str]) -> String {
        let out = new_file(name);
        let done = run(folder, &out, more);
        assert!(done.status.success() && done.stderr.is_empty(), "{done:?}");
        let text = std::fs::read_to_string(&out).unwrap();
        let made = process(&text);
        assert_eq!(made, read(&format!("bpmn/{expected}.process.xml")));
        let report: Value = serde_json::from_slice(&done.stdout).unwrap();
        let expected: Value =
            serde_json::from_str(&read(&format!("bpmn/{expected}.losses.json"))).unwrap();
        assert_eq!(report, expected);
        text
    }

    #[test]
    fn the_supplier_invoice_gives_the_bpmn_and_the_losses_that_were_written_by_hand() {
        let folder = root().join("examples/supplier-invoice");
        assert_made("invoice", &folder, "supplier-invoice", &[]);
    }

    #[test]
    fn odd_cases_give_the_same_file_whatever_the_order_of_the_records() {
        let made = [false, true].map(|is_turned| {
            let name = if is_turned { "odd-turned" } else { "odd" };
            let folder = sketched(name, "bpmn/odd-cases.json", is_turned);
            assert_made(name, &folder, "odd-cases", &["--process", "P"])
        });
        assert_eq!(made[0], made[1]);
    }

    #[test]
    fn a_process_of_which_nobody_is_known_has_no_lanes() {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bpmn-nobody");
        let records = serde_json::json!({
            "P": {"type": "process-definition", "has-element": ["A"]},
            "A": {"type": "process-activity", "activity_type": "manual"},
        });
        sketch::write(&folder, records.as_object().unwrap(), false);
        let out = new_file("nobody");
        let done = run(&folder, &out, &[]);
        assert!(done.status.success(), "{done:?}");
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(
            !text.contains("bpmn:lane") && text.contains("bpmnElement=\"A\""),
            "{text}"
        );
    }

    #[test]
    fn a_step_without_a_neighbor_is_not_given_to_anybody() {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bpmn-alone");
        let records = serde_json::json!({
            "P": {"type": "process-definition", "flow_style": "mixed", "has-element": ["A", "Z"]},
            "A": {"type": "process-activity", "activity_type": "manual", "activity-performed-by": ["R"]},
            "Z": {"type": "process-event", "event_position": "intermediate", "event_kind": "none"},
            "R": {"type": "role"},
        });
        sketch::write(&folder, records.as_object().unwrap(), false);
        let out = new_file("alone");
        let done = run(&folder, &out, &[]);
        let report: Value = serde_json::from_slice(&done.stdout).unwrap();
        assert_eq!(report["shown_otherwise"], serde_json::json!([]));
        let text = std::fs::read_to_string(&out).unwrap();
        let lane = text
            .split("name=\"Not stated\" mif:type=\"nobody\">")
            .nth(1)
            .unwrap();
        assert!(
            lane.trim_start().starts_with("<bpmn:flowNodeRef>Z<"),
            "{text}"
        );
    }

    #[test]
    fn a_file_is_never_replaced_and_an_unclear_process_is_refused() {
        let invoice = root().join("examples/supplier-invoice");
        let out = new_file("kept");
        std::fs::write(&out, "mine").unwrap();
        assert_eq!(run(&invoice, &out, &[]).status.code(), Some(3));
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "mine");
        let out = new_file("never");
        let odd = sketched("unclear", "bpmn/odd-cases.json", false);
        let done = run(&odd, &out, &[]);
        assert_eq!(done.status.code(), Some(4), "{done:?}");
        let nowhere = out.join("not/there.bpmn");
        assert_eq!(run(&invoice, &nowhere, &[]).status.code(), Some(5));
        assert!(!out.exists());
    }
}
