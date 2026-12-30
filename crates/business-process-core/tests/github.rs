//! The export of GitHub records, read from a stand-in. No test asks GitHub.

#[cfg(test)]
mod github {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use business_process_core::{
        Answer, EventLog, GitHub, GitHubError, GitHubLog, Repository, export_github,
    };
    use serde_json::{Value, json};

    const RECORDS: &str = include_str!("../../../fixtures/github-records/answers.json");

    /// Gives the answers that it holds, and says what it was asked for.
    #[derive(Default)]
    struct StandIn {
        answers: BTreeMap<String, Value>,
        asked: RefCell<Vec<String>>,
        limit: Option<usize>,
        /// A part of the path of what GitHub cannot make.
        fails: Option<&'static str>,
    }

    impl GitHub for StandIn {
        fn get(&self, path: &str) -> Result<Answer, GitHubError> {
            self.asked.borrow_mut().push(path.to_owned());
            if self
                .limit
                .is_some_and(|limit| self.asked.borrow().len() > limit)
            {
                return Err(GitHubError::Limit);
            }
            if self.fails.is_some_and(|part| path.contains(part)) {
                let (path, reason) = (path.to_owned(), "too large".to_owned());
                return Err(GitHubError::Failed { path, reason });
            }
            let (list, page) = path.rsplit_once("page=").unwrap_or((path, ""));
            let next = page.parse().map_or(0, |page: usize| page + 1);
            let found = self.answers.get(path).cloned();
            let not_found = || GitHubError::NotFound {
                path: path.to_owned(),
            };
            Ok(Answer {
                body: found.ok_or_else(not_found)?,
                has_next: self.answers.contains_key(&format!("{list}page={next}")),
            })
        }
    }

    fn records() -> StandIn {
        StandIn {
            answers: serde_json::from_str(RECORDS).unwrap(),
            ..StandIn::default()
        }
    }

    fn export(github: &StandIn) -> Result<GitHubLog, GitHubError> {
        let repository: Repository = "tidepool/tidepool".parse().unwrap();
        let since = "2026-03-01T00:00:00Z".parse().unwrap();
        let same = "Tidepool/TidePool".parse().unwrap();
        export_github(github, &[same, repository], since)
    }

    /// Each event as its time without the year, its id, and the objects besides its own.
    fn events(log: &Value) -> Vec<String> {
        let short = |text: &Value| {
            let text = text.as_str().unwrap().to_owned();
            text.replace("tidepool/tidepool", "")
        };
        let one = |event: &Value| {
            let objects = event["relationships"].as_array().unwrap().iter();
            let objects: Vec<String> = objects.map(|o| short(&o["objectId"])).collect();
            let time = short(&event["time"]);
            format!(
                "{} {} {}",
                &time[5..16],
                short(&event["id"]),
                objects.join(" ")
            )
        };
        log["events"].as_array().unwrap().iter().map(one).collect()
    }

    fn attributes<'a>(log: &'a Value, id: &str) -> BTreeMap<&'a str, &'a str> {
        let mut events = log["events"].as_array().unwrap().iter();
        let event = events.find(|e| e["id"] == id).unwrap();
        let all = event["attributes"].as_array().unwrap().iter();
        all.map(|a| (a["name"].as_str().unwrap(), a["value"].as_str().unwrap()))
            .collect()
    }

    #[test]
    fn every_event_has_its_time_and_the_objects_that_it_belongs_to() {
        let log = export(&records()).unwrap();
        assert_eq!(
            events(&log.to_ocel()),
            [
                // Made before the first day, but merged after it, so the whole pull request is there
                "02-27T09:00 #2/opened #2 @v1.0.1",
                "03-04T10:00 #2/merged #2 @v1.0.1",
                "03-05T12:00 @v1.0.1/published @v1.0.1",
                "03-08T09:00 #3/opened #3 @v1.1.0",
                "03-08T10:10 /actions/runs/91/attempts/1 #3 /actions/runs/91 @v1.1.0",
                "03-08T12:00 #3/review/31 #3 @v1.1.0",
                "03-09T09:00 #3/review/32 #3 @v1.1.0",
                "03-09T10:00 #3/merged #3 @v1.1.0",
                "03-10T11:20 /actions/runs/90/attempts/1 #3 /actions/runs/90 @v1.1.0",
                "03-10T11:50 /actions/runs/90/attempts/2 #3 /actions/runs/90 @v1.1.0",
                "03-10T12:00 @v1.1.0/published @v1.1.0",
                "03-11T09:00 #4/opened #4",
                "03-12T09:00 #4/closed #4",
                "03-12T11:10 /actions/runs/93/attempts/2 /actions/runs/93",
            ]
        );
        assert_eq!(log.size(), "14 events of 9 objects");
    }

    #[test]
    fn what_is_left_out_is_named() {
        assert_eq!(
            export(&records()).unwrap().notes(),
            [
                "left out: 1 x draft release",
                "left out: 1 x earlier attempt that GitHub no longer has",
                "left out: 1 x event without a time",
                "left out: 1 x review that is not submitted",
                "left out: 1 x workflow run that has not finished",
            ]
        );
    }

    #[test]
    fn an_event_says_what_happened_and_where_it_is_shown_and_names_nobody() {
        let log = export(&records()).unwrap().to_ocel();
        let review = attributes(&log, "tidepool/tidepool#3/review/32");
        let expected = [
            ("by", "person"),
            ("by_author", "false"),
            ("repository", "tidepool/tidepool"),
            ("result", "approved"),
            (
                "source",
                "https://github.com/tidepool/tidepool/pull/3#pullrequestreview-32",
            ),
        ];
        assert_eq!(review, expected.into());
        let own = attributes(&log, "tidepool/tidepool#3/review/31");
        assert_eq!((own["by_author"], own["result"]), ("true", "commented"));
        let run = attributes(&log, "tidepool/tidepool/actions/runs/90/attempts/1");
        let expected = [
            ("attempt", "1"),
            ("repository", "tidepool/tidepool"),
            ("result", "failure"),
            (
                "source",
                "https://github.com/tidepool/tidepool/actions/runs/90/attempts/1",
            ),
            ("started", "2026-03-10T11:00:00Z"),
            ("trigger", "push"),
        ];
        assert_eq!(run, expected.into());
        assert_eq!(
            attributes(&log, "tidepool/tidepool#4/opened")["by"],
            "unknown"
        );
        assert!(!log.to_string().to_lowercase().contains("invented"));
    }

    #[test]
    fn the_whole_log_is_as_expected() {
        let expected = include_str!("../../../fixtures/github-records/expected.ocel.json");
        let log = format!("{:#}\n", export(&records()).unwrap().to_ocel());
        assert_eq!(log, expected);
    }

    #[test]
    fn the_log_is_the_same_each_time_and_the_import_reads_it() {
        let log = export(&records()).unwrap().to_ocel().to_string();
        assert_eq!(log, export(&records()).unwrap().to_ocel().to_string());
        assert!(EventLog::parse(log.as_bytes(), Some("release")).is_ok());
    }

    #[test]
    fn every_page_is_read_and_an_item_that_moves_to_the_next_one_counts_once() {
        let mut github = StandIn::default();
        let run = |id: usize| json!({"id": id, "name": "CI", "status": "completed", "conclusion": "success", "created_at": "2026-03-02T00:00:00Z", "updated_at": "2026-03-02T00:01:00Z"});
        let mut answer = |path: &str, answer| {
            let path = format!("repos/tidepool/tidepool/{path}");
            github.answers.insert(path, answer);
        };
        answer("releases?per_page=100&page=1", json!([]));
        let pulls = "pulls?state=all&sort=updated&direction=desc&per_page=100&page=1";
        answer(pulls, json!([]));
        let runs =
            |ids: std::ops::Range<usize>| json!({"workflow_runs": ids.map(run).collect::<Value>()});
        answer("actions/runs?per_page=100&page=1", runs(0..100));
        answer("actions/runs?per_page=100&page=2", runs(99..199));
        answer("actions/runs?per_page=100&page=3", runs(199..199));
        answer(
            "actions/workflows?per_page=100&page=1",
            json!({"workflows": []}),
        );
        let log = export(&github).unwrap();
        assert_eq!(log.size(), "199 events of 199 objects");
        assert_eq!(github.asked.borrow().len(), 6);
    }

    #[test]
    fn a_release_that_cannot_be_compared_is_named() {
        let mut github = records();
        (github.answers).retain(|path, _| !path.contains("v1.0.0...v1.0.1"));
        let not_known = "its pull requests are not known, because";
        // v1.1.0 can still be compared with v1.0.1, so only its doubt is named
        let notes = export(&github).unwrap().notes();
        assert_eq!(
            notes[5..],
            [
                format!(
                    "tidepool/tidepool@v1.0.1: {not_known} GitHub cannot compare it with v1.0.0"
                ),
                "tidepool/tidepool@v1.1.0: some of its pull requests may belong to v1.0.0, because GitHub cannot compare it with v1.0.0".to_owned(),
            ]
        );
        let log = export(&github).unwrap().to_ocel();
        let merged = "03-09T10:00 #3/merged #3 @v1.1.0".to_owned();
        assert!(events(&log).contains(&merged));

        // The next release on that line does not say it again, and one without commits has no doubt
        for (commits, doubts) in [(json!([{"sha": "c9"}]), 1), (json!([]), 1)] {
            let mut github = records();
            (github.answers).retain(|path, _| !path.contains("v1.0.0...v1.0.1"));
            let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
            let draft = &mut github.answers.get_mut(releases).unwrap()[0];
            draft["draft"] = json!(false);
            draft["published_at"] = json!("2026-03-20T12:00:00Z");
            let next = "repos/tidepool/tidepool/compare/v1.1.0...v1.2.0?per_page=100&page=1";
            let answer = json!({"status": "ahead", "commits": commits});
            github.answers.insert(next.to_owned(), answer);
            let notes = export(&github).unwrap().notes();
            let found = notes
                .iter()
                .filter(|note| note.contains("may belong"))
                .count();
            assert_eq!(found, doubts, "{notes:?}");
        }
        let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
        let all = github.answers.get_mut(releases).unwrap().as_array_mut();
        all.unwrap().pop();
        let notes = export(&github).unwrap().notes();
        assert_eq!(
            notes[5..],
            [format!(
                "tidepool/tidepool@v1.0.1: {not_known} it is the first release"
            )]
        );
    }

    #[test]
    fn a_comparison_that_github_cannot_make_stops_nothing_else() {
        let github = StandIn {
            fails: Some("/compare/"),
            ..records()
        };
        let log = export(&github).unwrap();
        assert_eq!(log.size(), "14 events of 9 objects");
        assert_eq!(
            log.notes()
                .iter()
                .filter(|n| n.contains("failed to compare"))
                .count(),
            2
        );
        let github = StandIn {
            fails: Some("/reviews"),
            ..records()
        };
        assert!(matches!(export(&github), Err(GitHubError::Failed { .. })));
    }

    #[test]
    fn a_pull_request_belongs_to_the_first_release_that_holds_it() {
        let mut github = records();
        // The release of an older line comes in between, so the next one has all commits again
        let next = "repos/tidepool/tidepool/compare/v1.0.1...v1.1.0?per_page=100&page=1";
        let commits = github.answers.get_mut(next).unwrap()["commits"].as_array_mut();
        commits.unwrap().push(json!({"sha": "c1"}));
        let log = export(&github).unwrap().to_ocel();
        assert!(events(&log).contains(&"03-04T10:00 #2/merged #2 @v1.0.1".to_owned()));
        // The same if the first one was published before the first day
        let since = "2026-03-06T00:00:00Z".parse().unwrap();
        let pulls = "repos/tidepool/tidepool/pulls?state=all&sort=updated&direction=desc&per_page=100&page=1";
        github.answers.get_mut(pulls).unwrap()[2]["updated_at"] = json!("2026-03-07T00:00:00Z");
        let repository = "tidepool/tidepool".parse().unwrap();
        let log = export_github(&github, &[repository], since)
            .unwrap()
            .to_ocel();
        assert!(events(&log).contains(&"03-04T10:00 #2/merged #2".to_owned()));
    }

    #[test]
    fn what_the_first_release_may_hold_is_not_given_to_a_later_one() {
        let mut github = records();
        let mut set = |path: &str, answer| {
            let path = format!("repos/tidepool/tidepool/{path}?per_page=100&page=1");
            github.answers.insert(path, answer);
        };
        // v1.0.1 is of an older line than v1.0.0, so v1.1.0 has the commits of v1.0.0 again
        let commits = |all: &[&str]| {
            let all: Value = all.iter().map(|sha| json!({"sha": sha})).collect();
            json!({"status": "diverged", "commits": all})
        };
        set("compare/v1.0.0...v1.0.1", commits(&["b1"]));
        set("compare/v1.0.1...v1.1.0", commits(&["c1", "c2", "c3"]));
        set("compare/v1.0.0...v1.1.0", commits(&["b1", "c2", "c3"]));
        let log = export(&github).unwrap().to_ocel();
        let all = events(&log);
        assert!(
            all.contains(&"03-04T10:00 #2/merged #2".to_owned()),
            "{all:?}"
        );
        assert!(
            all.contains(&"03-09T10:00 #3/merged #3 @v1.1.0".to_owned()),
            "{all:?}"
        );
    }

    #[test]
    fn a_run_belongs_to_the_release_of_its_tag_and_not_to_another_of_the_same_commit() {
        let mut github = records();
        let runs = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
        let run = &mut github.answers.get_mut(runs).unwrap()["workflow_runs"][2];
        run["head_branch"] = json!("v1.0.1");
        let log = export(&github).unwrap().to_ocel();
        let expected = "03-10T11:50 /actions/runs/90/attempts/2 #3 /actions/runs/90 @v1.0.1";
        assert!(events(&log).contains(&expected.to_owned()));
    }

    #[test]
    fn a_run_goes_by_the_name_of_its_workflow_or_of_its_file() {
        let mut github = records();
        let workflows = "repos/tidepool/tidepool/actions/workflows?per_page=100&page=1";
        github
            .answers
            .insert(workflows.to_owned(), json!({"workflows": []}));
        let runs = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
        let run = &mut github.answers.get_mut(runs).unwrap()["workflow_runs"][2];
        run["event"] = json!("release");
        run["head_sha"] = json!("c7");
        let log = export(&github).unwrap().to_ocel();
        let text = log.to_string();
        assert!(text.contains("\"Run the workflow release.yml\""), "{text}");
        assert!(!text.to_lowercase().contains("invented"));
        // A run that the publication started belongs to the release
        let expected = "03-10T11:50 /actions/runs/90/attempts/2 /actions/runs/90 @v1.1.0";
        assert!(events(&log).contains(&expected.to_owned()));
    }

    #[test]
    fn events_of_one_second_keep_the_order_of_the_work() {
        let mut github = records();
        let pulls = "repos/tidepool/tidepool/pulls?state=all&sort=updated&direction=desc&per_page=100&page=1";
        github.answers.get_mut(pulls).unwrap()[1]["merged_at"] = json!("2026-03-09T09:00:00Z");
        github.answers.get_mut(pulls).unwrap()[1]["user"] = Value::Null;
        let log = export(&github).unwrap().to_ocel();
        let of_second: Vec<String> = (events(&log).into_iter())
            .filter(|event| event.starts_with("03-09T09:00"))
            .collect();
        assert_eq!(
            of_second,
            [
                "03-09T09:00 #3/review/32 #3 @v1.1.0",
                "03-09T09:00 #3/merged #3 @v1.1.0",
            ]
        );
        // Nobody knows whether an account that is gone was the author
        let review = attributes(&log, "tidepool/tidepool#3/review/32");
        assert_eq!(review["by_author"], "unknown");
    }

    #[test]
    fn a_tag_is_written_as_a_part_of_an_address() {
        let mut github = records();
        let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
        github.answers.get_mut(releases).unwrap()[1]["tag_name"] = json!("a/ü?");
        export(&github).unwrap();
        let asked = github.asked.borrow().join(" ");
        assert!(
            asked.contains("/compare/v1.0.1...a%2F%C3%BC%3F?per_page"),
            "{asked}"
        );
    }

    #[test]
    fn a_log_with_a_part_missing_is_never_given() {
        let all = {
            let github = records();
            export(&github).unwrap();
            github.asked.into_inner().len()
        };
        for limit in 0..all {
            let github = StandIn {
                limit: Some(limit),
                ..records()
            };
            assert!(
                matches!(export(&github), Err(GitHubError::Limit)),
                "{limit}"
            );
        }
        let mut github = records();
        github.answers.retain(|path, _| !path.contains("/pulls/3/"));
        assert!(matches!(export(&github), Err(GitHubError::NotFound { .. })));
        let mut github = records();
        for answer in github.answers.values_mut() {
            *answer = json!({"message": "Something else"});
        }
        assert!(matches!(export(&github), Err(GitHubError::Form { .. })));
    }

    #[test]
    fn only_the_name_of_a_repository_is_taken() {
        for name in [
            "",
            "a",
            "a/",
            "/a",
            "a/b/c",
            "a/..",
            "a/b?c",
            "https://x/y",
            "-a b/c",
        ] {
            let error = name.parse::<Repository>().unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("is not the name of a repository")
            );
        }
    }
}
