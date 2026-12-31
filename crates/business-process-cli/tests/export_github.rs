//! `business-process export-github` with a stand-in for `gh`. No test asks GitHub.

#[cfg(unix)]
#[cfg(test)]
mod temporary;

#[cfg(test)]
mod export_github {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value, json};

    use crate::temporary::temporary;

    /// Gives the answer that a file holds, or what gh says about something that is not there.
    const GH: &str = r#"#!/bin/sh
[ "$1 $2 $3 $4" = "api --method GET --include" ] || { echo "gh: only reads are allowed" >&2; exit 1; }
echo >> "$ANSWERS/asked"
[ -z "$SAYS" ] || { echo "$SAYS" >&2; exit 1; }
file="$ANSWERS/$(printf %s "$5" | tr '/?&=' '____')"
[ -f "$file" ] || { printf 'hint: something for a person\ngh: Not Found (HTTP 404)\n' >&2; exit 1; }
[ "$CLICOLOR_FORCE$GH_FORCE_TTY$GH_DEBUG$DEBUG" = 0 ] || { echo "gh: colors are on" >&2; exit 1; }
printf 'HTTP/2.0 200 OK\r\nContent-Type: application/json\r\n'
[ ! -f "${file%1}2" ] || printf 'Link: <https://api.github.com/?page=2>; rel="next", <https://api.github.com/?page=2>; rel="last"\r\n'
printf '\r\n'
cat "$file"
"#;

    fn folder(name: &str) -> PathBuf {
        let folder = temporary().join(format!("export-{name}"));
        if folder.exists() {
            std::fs::remove_dir_all(&folder).unwrap();
        }
        std::fs::create_dir_all(folder.join("answers")).unwrap();
        std::fs::create_dir_all(folder.join(".mif")).unwrap();
        // A bundle of its own, or the records of all tests would count as one set
        std::fs::write(folder.join(".mif/config.yaml"), "linked_bundles: []\n").unwrap();
        let gh = folder.join("gh");
        std::fs::write(&gh, GH).unwrap();
        std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
        let records = include_str!("../../../fixtures/github-records/answers.json");
        let answers: serde_json::Map<String, Value> = serde_json::from_str(records).unwrap();
        for (path, answer) in answers {
            let file = path.replace(['/', '?', '&', '='], "_");
            std::fs::write(folder.join("answers").join(file), answer.to_string()).unwrap();
        }
        folder
    }

    fn command(folder: &Path, path: &str, since: &str, out: &str) -> std::io::Result<Output> {
        Command::new(env!("CARGO_BIN_EXE_business-process"))
            .current_dir(folder)
            .env("PATH", path)
            .args(["export-github", "--since", since, "--out", out])
            .args(["--repo", REPOSITORY])
            .output()
    }

    fn run(folder: &Path, says: &str, repository: &str) -> (Option<i32>, String, String) {
        let path = format!("{}:/usr/bin:/bin", folder.display());
        let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .current_dir(folder)
            .env("PATH", path)
            .env("ANSWERS", folder.join("answers"))
            .env("SAYS", says)
            .env("CLICOLOR_FORCE", "1")
            .env("GH_FORCE_TTY", "1")
            .env("GH_DEBUG", "1")
            .env("DEBUG", "1")
            .args([
                "export-github",
                "--since",
                "2026-03-01",
                "--out",
                "log.json",
            ])
            .args(["--repo", repository])
            .output()
            .unwrap();
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
        (done.status.code(), text(&done.stdout), text(&done.stderr))
    }

    const REPOSITORY: &str = "tidepool/tidepool";

    #[test]
    fn the_log_is_written_once_and_the_rest_is_said() {
        let folder = folder("log");
        let (code, out, err) = run(&folder, "", REPOSITORY);
        assert_eq!((code, err.as_str()), (Some(1), ""));
        assert!(
            out.starts_with("15 events of 10 objects written to log.json, after 16 requests to GitHub\nleft out: 1 x draft"),
            "{out}"
        );
        let log = std::fs::read_to_string(folder.join("log.json")).unwrap();
        let log: Value = serde_json::from_str(&log).unwrap();
        assert_eq!(log["events"].as_array().unwrap().len(), 15);
        // Nothing is read if the result has no place to go
        let (code, _, err) = run(&folder, "gh: not to be asked", REPOSITORY);
        assert_eq!(code, Some(3));
        assert!(err.contains("'log.json' is already there"), "{err}");
    }

    #[test]
    fn a_page_that_is_not_full_can_have_another_one() {
        let folder = folder("pages");
        let page =
            |number| format!("repos_tidepool_tidepool_pulls_3_reviews_per_page_100_page_{number}");
        let first = std::fs::read_to_string(folder.join("answers").join(page(1))).unwrap();
        let second = first
            .replace("\"id\":31", "\"id\":33")
            .replace("\"id\":32", "\"id\":34");
        std::fs::write(folder.join("answers").join(page(2)), second).unwrap();
        let (_, out, err) = run(&folder, "", REPOSITORY);
        assert!(out.starts_with("17 events of 10 objects"), "{out}{err}");
    }

    #[test]
    fn a_long_export_says_how_many_requests_it_has_sent() {
        let folder = folder("long");
        let runs = "repos_tidepool_tidepool_actions_runs_per_page_100_page_1";
        let runs = folder.join("answers").join(runs);
        let mut answer: Value =
            serde_json::from_str(&std::fs::read_to_string(&runs).unwrap()).unwrap();
        // One request for each attempt before the last one
        answer["workflow_runs"][1]["run_attempt"] = Value::from(100);
        std::fs::write(&runs, answer.to_string()).unwrap();
        let (_, out, err) = run(&folder, "", REPOSITORY);
        assert_eq!(
            err,
            "50 requests sent to GitHub\n100 requests sent to GitHub\n"
        );
        assert!(out.contains(", after 114 requests to GitHub\n"), "{out}");
    }

    /// Records of how a pull request is checked: the check runs again until it passes.
    fn write_process(folder: &Path) {
        std::fs::create_dir(folder).unwrap();
        let step = |id: &str, name: &str| json!({"entity_type": "process-activity", "entity_id": id, "name": name});
        let mut check = step("check", "Run the workflow CI");
        check["work_outputs"] =
            json!([{"label": "Result", "allowed_values": ["success", "failure"]}]);
        let outcome = |label: &str, value: &str, target: &str| json!({"label": label, "target_id": target, "test": {"input": "Result", "operator": "equal", "value": value}});
        let outcomes = [
            outcome("Passed", "success", "review"),
            outcome("Failed", "failure", "check"),
        ];
        let split = json!({"entity_type": "decision-point", "entity_id": "D", "gateway_kind": "exclusive", "direction": "split", "outcomes": outcomes});
        let process =
            json!({"entity_type": "process-definition", "entity_id": "whole", "name": "All of it"});
        let parts = ["open", "check", "D", "review", "merge"];
        for (id, entity, link, targets) in [
            (
                "open",
                step("open", "Open the pull request"),
                "followed-by",
                &["check"][..],
            ),
            ("check", check, "followed-by", &["D"]),
            ("D", split, "followed-by", &["review", "check"]),
            (
                "review",
                step("review", "Review the pull request"),
                "followed-by",
                &["merge"],
            ),
            (
                "merge",
                step("merge", "Merge the pull request"),
                "followed-by",
                &[],
            ),
            ("whole", process, "has-element", &parts),
        ] {
            let links = targets.iter();
            let links = links.map(|to| json!({"type": link, "target": format!("urn:mif:{to}")}));
            let links: Value = links.collect();
            let front = json!({"id": id, "entity": entity, "relationships": links});
            let file = folder.join(format!("{id}.md"));
            std::fs::write(file, format!("---\n{front}\n---\n")).unwrap();
        }
    }

    #[test]
    fn the_import_counts_an_exported_log() {
        let folder = folder("import");
        assert_eq!(run(&folder, "", REPOSITORY).0, Some(1));
        write_process(&folder.join("records"));
        let done = Command::new(env!("CARGO_BIN_EXE_business-process"))
            .current_dir(&folder)
            .args(["import-log", "log.json", "--records", "records"])
            .args(["--case-type", "pull request", "--decision", "D", "result"])
            .output()
            .unwrap();
        let mut found: Value = serde_json::from_slice(&done.stdout).unwrap();
        found.as_object_mut().unwrap().remove("log_digest");
        // Made by hand from the answers
        let expected = json!({
            "cases": 3,
            "started": "2026-02-27T09:00:00Z",
            "ended": "2026-03-12T09:00:00Z",
            "events_by_activity": {
                "Open the pull request": 3,
                "Merge the pull request": 2,
                // The first run failed, on an earlier commit
                "Run the workflow CI": 2,
                "Review the pull request": 2,
                "Run the workflow Release": 2,
                "Close the pull request without a merge": 1,
            },
            "unclear_counts": {"D": 0},
            "activity_counts": {"open": 3, "check": 2, "review": 2, "merge": 2},
            "decision_counts": {"D": {"Passed": [1, 2], "Failed": [1, 2]}},
            // The second pull request was merged without a check or a review, but the log does not
            // show that these were done before its time
            "skipped_counts": {
                "open": {"case_count": 2, "without_count": 0, "late_count": 0, "unclear_count": 0},
                "check": {"case_count": 2, "without_count": 0, "late_count": 0, "unclear_count": 1},
                "review": {"case_count": 2, "without_count": 0, "late_count": 0, "unclear_count": 1},
            },
            "unmatched_activities": ["Run the workflow Release", "Close the pull request without a merge"],
            "without": [],
            "notes": [
                // Two releases, and a run on a commit of no pull request
                "3 events of no case, left out",
                // The second pull request was merged without a check
                "D: 1 case that passed the decision more often than it has values, and only the values are counted",
            ],
        });
        assert_eq!(found, expected);
        assert_eq!(done.status.code(), Some(1));
    }

    #[test]
    fn a_refusal_stops_the_export_and_leaves_no_log() {
        let folder = folder("refused");
        // What GitHub says, how often it is asked, and what the person reads
        for (says, asked, expected) in [
            (
                "gh: API rate limit exceeded for user ID 1. (HTTP 403)",
                1,
                "no more requests for now\n  Fix: wait",
            ),
            ("gh: Bad credentials (HTTP 401)", 1, "gh: Bad credentials"),
            ("gh: Unprocessable (HTTP 422)", 1, "GitHub could not make"),
            ("gh: Server Error (HTTP 502)", 3, "GitHub could not make"),
            ("error connecting to api.github.com", 3, "error connecting"),
        ] {
            let list = folder.join("answers/asked");
            let _ = std::fs::remove_file(&list);
            let (code, out, err) = run(&folder, says, REPOSITORY);
            assert_eq!((code, out.as_str()), (Some(5), ""), "{err}");
            assert!(err.contains(expected), "{err}");
            assert_eq!(
                std::fs::read_to_string(&list).unwrap().lines().count(),
                asked
            );
            assert!(!folder.join("log.json").exists());
        }
        let (code, _, err) = run(&folder, "", "tidepool/none");
        assert_eq!(code, Some(5));
        assert!(err.contains("GitHub has no 'repos/tidepool/none'"), "{err}");
        let (code, _, err) = run(&folder, "", "tidepool");
        assert_eq!(code, Some(2));
        assert!(err.contains("is not the name of a repository"), "{err}");
        // Only this folder, because the computer may have a gh of its own
        std::fs::remove_file(folder.join("gh")).unwrap();
        let done = command(
            &folder,
            &folder.display().to_string(),
            "2026-03-01",
            "log.json",
        );
        let done = done.unwrap();
        let (code, err) = (done.status.code(), String::from_utf8(done.stderr).unwrap());
        assert_eq!(code, Some(4));
        assert!(err.contains("gh could not be started"), "{err}");
    }

    #[test]
    fn what_cannot_work_is_said_before_anything_is_read() {
        let folder = folder("early");
        std::os::unix::fs::symlink("nowhere", folder.join("gone.json")).unwrap();
        for (since, out, code, expected) in [
            (
                "2026-03-01",
                "none/log.json",
                5,
                "cannot write 'none/log.json'",
            ),
            ("9999-12-31", "log.json", 2, "has not come yet"),
            ("26-12-01", "log.json", 2, "write the day as 2026-12-01"),
            ("2999-01-01", "log.json", 2, "has not come yet"),
            (
                "2026-03-01T12:00",
                "log.json",
                2,
                "write the day as 2026-12-01",
            ),
            ("2026-03-01", "gone.json", 3, "'gone.json' is already there"),
        ] {
            let done = command(&folder, "", since, out).unwrap();
            let err = String::from_utf8(done.stderr).unwrap();
            assert_eq!(done.status.code(), Some(code), "{err}");
            assert!(err.contains(expected), "{err}");
        }
    }
}
