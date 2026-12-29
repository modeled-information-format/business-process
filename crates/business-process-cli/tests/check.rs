//! The command as a person runs it.

#[cfg(test)]
mod check {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    fn run(folder: &Path) -> (Option<i32>, String, String) {
        let done: Output = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .arg("check")
            .arg(folder)
            .output()
            .unwrap();
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
        (done.status.code(), text(&done.stdout), text(&done.stderr))
    }

    fn folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if folder.exists() {
            std::fs::remove_dir_all(&folder).unwrap();
        }
        std::fs::create_dir_all(folder.join("below")).unwrap();
        folder
    }

    const ACTIVITY: &str = "---\nid: a\nentity:\n  entity_type: process-activity\n  entity_id: A\n  status: draft\n---\n\nInvented.\n";

    #[test]
    fn the_examples_have_no_problems() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (records, count) in [
            ("examples/supplier-invoice", 24),
            ("fixtures/tidepool-release/records", 49),
        ] {
            let expected = format!("{count} documents checked, 0 problems\n");
            assert_eq!(run(&root.join(records)), (Some(0), expected, String::new()));
        }
    }

    #[test]
    fn a_problem_is_named_with_its_file_and_gives_status_1() {
        let folder = folder("problem");
        let file = folder.join("below/a.md");
        std::fs::write(&file, ACTIVITY).unwrap();
        std::fs::write(folder.join("note.md"), "No front matter\n").unwrap();
        std::fs::write(folder.join("page.md"), "---\ntitle: No id\n---\n").unwrap();
        let problem = format!("{}: has no activity-performed-by link", file.display());
        let expected = format!("{problem}\n1 documents checked, 1 problems\n");
        assert_eq!(run(&folder), (Some(1), expected, String::new()));
    }

    #[test]
    fn a_check_that_could_not_run_gives_status_4() {
        let folder = folder("stopped");
        let stops = |path: &Path, message: &str| {
            let (code, out, err) = run(path);
            assert_eq!((code, out.as_str()), (Some(4), ""));
            assert!(
                err.starts_with("Error: ") && err.contains(message) && err.contains("\n  Fix: "),
                "{err}"
            );
        };
        stops(&folder, "no MIF documents in");
        stops(&folder.join("no-such-folder"), "cannot read");
        std::fs::write(folder.join("bad.md"), "---\nid: [\n---\n").unwrap();
        stops(&folder, "the front matter of");
        std::fs::write(folder.join("bad.md"), [b'-', 0xff]).unwrap();
        stops(&folder, "Fix: save the file as UTF-8");
    }
}
