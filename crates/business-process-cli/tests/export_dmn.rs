//! `business-process export-dmn` against DMN and loss reports that were written by hand.

#[cfg(test)]
mod sketch;

#[cfg(test)]
mod temporary;

#[cfg(test)]
mod export_dmn {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use serde_json::Value;

    use crate::sketch;
    use crate::temporary::temporary;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn read(name: &str) -> String {
        std::fs::read_to_string(root().join("fixtures/dmn").join(name)).unwrap()
    }

    fn assert_made(name: &str, folder: &Path, expected: &str) {
        let out = temporary().join(format!("{name}.dmn"));
        let _ = std::fs::remove_file(&out);
        let mut command = Command::new(env!("CARGO_BIN_EXE_business-process"));
        command.arg("export-dmn").arg(folder).arg("--out").arg(&out);
        let done = command.output().unwrap();
        assert!(done.status.success() && done.stderr.is_empty(), "{done:?}");
        let made = std::fs::read_to_string(&out).unwrap();
        assert_eq!(made, read(&format!("{expected}.dmn")));
        let report: Value = serde_json::from_slice(&done.stdout).unwrap();
        let expected = read(&format!("{expected}.losses.json"));
        assert_eq!(report, serde_json::from_str::<Value>(&expected).unwrap());
    }

    #[test]
    fn the_supplier_invoice_gives_the_dmn_that_was_written_by_hand() {
        let folder = root().join("examples/supplier-invoice");
        assert_made("invoice", &folder, "supplier-invoice");
    }

    #[test]
    fn odd_decisions_give_the_same_file_whatever_the_order_of_the_records() {
        let whole: Value = serde_json::from_str(&read("odd-decisions.json")).unwrap();
        for is_turned in [false, true] {
            let name = format!("odd-decisions-{is_turned}");
            let folder = temporary().join(format!("dmn-{name}"));
            sketch::write(&folder, whole["records"].as_object().unwrap(), is_turned);
            assert_made(&name, &folder, "odd-decisions");
        }
    }
}
