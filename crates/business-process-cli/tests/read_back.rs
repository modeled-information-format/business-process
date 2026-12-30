//! `business-process read-back` against texts that were written by hand, byte for byte.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod read_back {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::Value;

    use crate::sketch;

    const ODD: &str = include_str!("../../../fixtures/readback/odd-cases.json");
    const ODD_TEXT: &str = include_str!("../../../fixtures/readback/odd-cases.md");

    fn run(folder: &Path, more: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.arg("read-back").arg(folder).args(more);
        command.output().unwrap()
    }

    fn assert_text(done: &Output, expected: &str) {
        assert!(done.stderr.is_empty() && done.status.success(), "{done:?}");
        assert_eq!(String::from_utf8_lossy(&done.stdout), expected);
    }

    fn odd(name: &str, is_turned: bool) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("read-back-{name}"));
        let whole: Value = serde_json::from_str(ODD).unwrap();
        sketch::write(&folder, whole["records"].as_object().unwrap(), is_turned);
        folder
    }

    #[test]
    fn whole_examples_give_the_texts_that_were_written_by_hand() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (records, text) in [
            (
                "fixtures/tidepool-release/records",
                "fixtures/tidepool-release/expected/readback.md",
            ),
            (
                "examples/supplier-invoice",
                "fixtures/readback/supplier-invoice.md",
            ),
        ] {
            let expected = std::fs::read_to_string(root.join(text)).unwrap();
            assert_text(&run(&root.join(records), &[]), &expected);
        }
    }

    #[test]
    fn odd_cases_give_their_text_whatever_the_order_of_the_files() {
        for (name, is_turned) in [("straight", false), ("turned", true)] {
            assert_text(
                &run(&odd(name, is_turned), &["--process", "LEND"]),
                ODD_TEXT,
            );
        }
    }

    #[test]
    fn several_processes_are_refused_with_what_to_do() {
        let done = run(&odd("several", false), &[]);
        assert_eq!(done.status.code(), Some(4));
        assert!(done.stdout.is_empty());
        let expected = "Error: the process is not clear; the records hold: LEND, LEND-2\n  Fix: name the entity_id of one definition with --process\n";
        assert_eq!(String::from_utf8_lossy(&done.stderr), expected);
    }
}
