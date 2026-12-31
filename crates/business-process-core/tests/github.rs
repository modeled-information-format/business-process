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
        export_github(github, &[repository], since)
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
                // It ran on a commit before the last one of the pull request, and failed
                "03-08T09:20 /actions/runs/89/attempts/1 #3 /actions/runs/89 @v1.1.0",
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
        assert_eq!(log.size(), "15 events of 10 objects");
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
        let repository = json!({"full_name": "tidepool/tidepool"});
        (github.answers).insert("repos/tidepool/tidepool".to_owned(), repository);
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
        assert_eq!(github.asked.borrow().len(), 7);
        assert_eq!(log.notes(), Vec::<String>::new());

        // GitHub ends some lists too soon, and then counts more than it gives
        let first = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
        for (total, notes) in [(199, 0), (200, 1)] {
            github.answers.get_mut(first).unwrap()["total_count"] = json!(total);
            let found = export(&github).unwrap().notes();
            assert_eq!(found.len(), notes, "{found:?}");
        }
        assert_eq!(
            export(&github).unwrap().notes(),
            ["tidepool/tidepool: GitHub counts 200 workflow runs, but gave only 199 of them"]
        );
    }

    const RUNS: &str = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
    const ONLY_ATTEMPT: &str = "repos/tidepool/tidepool/actions/runs/91/attempts/1";

    /// The records, but the list says that run 91 last changed at this time.
    fn records_with_a_run_changed(updated: &str) -> StandIn {
        let mut github = records();
        let runs = github.answers.get_mut(RUNS).unwrap()["workflow_runs"].as_array_mut();
        let run = (runs.unwrap().iter_mut()).find(|run| run["id"] == 91);
        let run = run.unwrap();
        run["created_at"] = json!("2026-05-02T21:02:10Z");
        run["run_started_at"] = json!("2026-05-02T21:02:10Z");
        run["updated_at"] = json!(updated);
        let mut attempt = run.clone();
        attempt["updated_at"] = json!("2026-05-02T21:02:56Z");
        github.answers.insert(ONLY_ATTEMPT.to_owned(), attempt);
        github
    }

    #[test]
    fn a_run_that_github_changed_long_after_it_ended_keeps_its_time() {
        let github = records_with_a_run_changed("2026-12-01T03:00:00Z");
        let log = export(&github).unwrap();
        let expected = "05-02T21:02 /actions/runs/91/attempts/1 #3 /actions/runs/91 @v1.1.0";
        assert!(has(&log, expected), "{:?}", events(&log.to_ocel()));
        let id = "tidepool/tidepool/actions/runs/91/attempts/1";
        assert_eq!(attributes(&log.to_ocel(), id)["result"], "success");
        // Without the attempt the time is not known, and the one of the list would be wrong
        let mut github = records_with_a_run_changed("2026-12-01T03:00:00Z");
        github.answers.remove(ONLY_ATTEMPT);
        let log = export(&github).unwrap();
        assert!(!log.to_ocel().to_string().contains("runs/91/attempts"));
        // The records already hold one other event without a time
        let note = "left out: 2 x event without a time".to_owned();
        assert!(log.notes().contains(&note), "{:?}", log.notes());
    }

    #[test]
    fn the_attempt_is_asked_for_only_if_the_run_changed_over_an_hour_after_its_start() {
        let is_asked = |updated| {
            let github = records_with_a_run_changed(updated);
            export(&github).unwrap();
            let asked = github.asked.borrow();
            asked.iter().any(|path| path == ONLY_ATTEMPT)
        };
        assert!(!is_asked("2026-05-02T22:02:10Z"));
        assert!(is_asked("2026-05-02T22:02:11Z"));
    }

    const PULLS: &str =
        "repos/tidepool/tidepool/pulls?state=all&sort=updated&direction=desc&per_page=100&page=1";

    /// Puts in the commits of a pull request.
    fn set_pull_commits(github: &mut StandIn, number: u8, commits: impl Iterator<Item = String>) {
        let commits: Vec<Value> = commits.map(|sha| json!({"sha": sha})).collect();
        for (place, page) in commits.chunks(100).enumerate() {
            let place = place + 1;
            let path =
                format!("repos/tidepool/tidepool/pulls/{number}/commits?per_page=100&page={place}");
            github.answers.insert(path, json!(page));
        }
    }

    #[test]
    fn a_run_belongs_to_each_pull_request_that_has_its_commit() {
        // The fourth pull request is stacked on the third one
        let mut github = records();
        let both = ["h3a", "h3", "h4"].map(str::to_owned);
        set_pull_commits(&mut github, 4, both.into_iter());
        let log = export(&github).unwrap();
        assert!(has(
            &log,
            "03-08T09:20 /actions/runs/89/attempts/1 #3 #4 /actions/runs/89 @v1.1.0"
        ));
    }

    #[test]
    fn a_pull_request_with_more_commits_than_github_gives_is_named() {
        for (number, is_named) in [(249, false), (250, true)] {
            let mut github = records();
            let commits = (0..number).map(|n| format!("x{n}"));
            set_pull_commits(&mut github, 3, commits);
            let notes = export(&github).unwrap().notes();
            let note = "tidepool/tidepool#3: GitHub gives no more than 250 commits of a pull request, so runs on its other commits may lack their link to it";
            let is_there = notes.iter().any(|found| found == note);
            assert_eq!(is_there, is_named, "{notes:?}");
            // The last commit is known without the list
            let expected = "03-08T10:10 /actions/runs/91/attempts/1 #3 /actions/runs/91 @v1.1.0";
            assert!(has(&export(&github).unwrap(), expected));
        }
    }

    #[test]
    fn numbers_in_the_ids_are_compared_as_numbers() {
        let mut github = records();
        let reviews = "repos/tidepool/tidepool/pulls/3/reviews?per_page=100&page=1";
        let both = github.answers.get_mut(reviews).unwrap();
        for (place, id) in [(0, 10), (1, 9)] {
            both[place]["id"] = json!(id);
            both[place]["submitted_at"] = json!("2026-03-09T09:00:00Z");
        }
        let found = events(&export(&github).unwrap().to_ocel());
        let place = |id: &str| found.iter().position(|event| event.contains(id)).unwrap();
        assert!(place("/review/9 ") < place("/review/10 "), "{found:?}");
    }

    const COMMITS: &str = "repos/tidepool/tidepool/commits?sha=refs%2Ftags%2F";

    /// Puts in the commits of a tag, each with those before it.
    fn set_commits(github: &mut StandIn, tag: &str, commits: &[(&str, &[&str])]) {
        let shas = |all: &[&str]| all.iter().map(|sha| json!({"sha": sha})).collect::<Value>();
        let one = |(sha, before): &(&str, &[&str])| json!({"sha": sha, "parents": shas(before)});
        let path = format!("{COMMITS}{tag}&per_page=100&page=1");
        let answer = commits.iter().map(one).collect();
        github.answers.insert(path, answer);
    }

    fn has(log: &GitHubLog, event: &str) -> bool {
        events(&log.to_ocel()).contains(&event.to_owned())
    }

    #[test]
    fn a_release_whose_tag_is_gone_is_named() {
        let mut github = records();
        (github.answers).remove(&format!("{COMMITS}v1.0.1&per_page=100&page=1"));
        let log = export(&github).unwrap();
        assert_eq!(
            log.notes()[5..],
            [
                "tidepool/tidepool@v1.0.1: GitHub did not give the commits of its tag, so its pull requests are not known, and a later release may have them"
            ]
        );
        assert!(has(&log, "03-04T10:00 #2/merged #2 @v1.1.0"));

        // An old release is named only if a release in the log may have its pull requests
        let old = format!("{COMMITS}v1.0.0&per_page=100&page=1");
        let mut github = records();
        github.answers.remove(&old);
        assert_eq!(export(&github).unwrap().notes().len(), 5);
        let pull = &mut github.answers.get_mut(PULLS).unwrap()[2];
        pull["merged_at"] = json!("2026-01-30T12:00:00Z");
        let notes = export(&github).unwrap().notes();
        assert!(notes[5].contains("@v1.0.0"), "{notes:?}");
    }

    #[test]
    fn a_tag_that_was_moved_takes_no_pull_requests() {
        let mut github = records();
        // The first release is a nightly one, and its tag now has the newest commit
        let path = format!("{COMMITS}v1.0.0&per_page=100&page=1");
        let all: &[(&str, &[&str])] = &[
            ("c3", &["c2"]),
            ("c2", &["c1"]),
            ("c1", &["c0"]),
            ("c0", &[]),
        ];
        set_commits(&mut github, "v1.0.0", all);
        let newest = &mut github.answers.get_mut(&path).unwrap()[0];
        newest["commit"] = json!({"committer": {"date": "2026-03-09T10:00:00Z"}});
        let log = export(&github).unwrap();
        assert!(has(&log, "03-09T10:00 #3/merged #3 @v1.1.0"));
        assert!(has(&log, "03-04T10:00 #2/merged #2 @v1.0.1"));
        // In the log it is named
        let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
        let nightly = &mut github.answers.get_mut(releases).unwrap()[3];
        nightly["published_at"] = json!("2026-03-02T12:00:00Z");
        let notes = export(&github).unwrap().notes();
        assert!(notes[5].contains("@v1.0.0: its tag was moved"), "{notes:?}");
    }

    #[test]
    fn what_github_fails_to_give_is_named_or_stops_the_export() {
        let fails = |part| StandIn {
            fails: Some(part),
            ..records()
        };
        let notes = export(&fails("/tidepool/commits?")).unwrap().notes();
        let gaps = notes
            .iter()
            .filter(|note| note.contains("did not give the commits"));
        assert_eq!(gaps.count(), 2);
        for part in [
            "/reviews",
            "/3/commits",
            "/releases",
            "/runs",
            "/workflows",
            "/pulls",
        ] {
            let failed = export(&fails(part));
            assert!(matches!(failed, Err(GitHubError::Failed { .. })), "{part}");
        }
        // A history that ends too soon would give wrong links
        for commits in [&[][..], &[("c3", &["c2"][..])]] {
            let mut github = records();
            set_commits(&mut github, "v1.1.0", commits);
            assert!(matches!(export(&github), Err(GitHubError::Form { .. })));
        }
    }

    #[test]
    fn a_pull_request_belongs_to_the_first_release_that_holds_it() {
        // v1.0.1 is a patch of an older line, and v1.1.0 joins both
        let mut github = records();
        set_commits(&mut github, "v1.0.0", &[("c1", &["c0"]), ("c0", &[])]);
        set_commits(&mut github, "v1.0.1", &[("b1", &["c0"]), ("c0", &[])]);
        let joined: &[(&str, &[&str])] = &[
            ("c3", &["c1", "b1"]),
            ("b1", &["c0"]),
            ("c1", &["c0"]),
            ("c0", &[]),
        ];
        set_commits(&mut github, "v1.1.0", joined);
        let log = export(&github).unwrap();
        // v1.0.0 was published before the first day, so it is not in the log
        assert!(has(&log, "03-04T10:00 #2/merged #2"));
        assert!(has(&log, "03-09T10:00 #3/merged #3 @v1.1.0"));

        // Of two releases in one second, the one that was made first comes first
        let mut github = records();
        let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
        github.answers.get_mut(releases).unwrap()[1]["published_at"] =
            json!("2026-03-05T12:00:00Z");
        assert!(has(
            &export(&github).unwrap(),
            "03-04T10:00 #2/merged #2 @v1.0.1"
        ));
    }

    /// Adds a pull request of the repository itself that is closed now: merged with this commit at
    /// this time of a day in March, or not merged.
    fn add_pull(
        github: &mut StandIn,
        number: u8,
        (base, head): (&str, &str),
        merged: Option<(&str, &str)>,
    ) {
        let at = merged.map(|(time, _)| format!("2026-03-{time}:00Z"));
        let pull = json!({
            "id": 1000 + u64::from(number),
            "number": number,
            "state": "closed",
            "user": {"id": 1, "login": "invented-1", "type": "User"},
            "created_at": "2026-03-07T09:00:00Z",
            "updated_at": "2026-03-12T09:00:00Z",
            "merged_at": at,
            "closed_at": at.as_deref().unwrap_or("2026-03-12T09:00:00Z"),
            "merge_commit_sha": merged.map(|(_, commit)| commit),
            "head": {"sha": format!("h{number}"), "ref": head, "repo": {"full_name": "tidepool/tidepool"}},
            "base": {"ref": base},
            "html_url": format!("https://github.com/tidepool/tidepool/pull/{number}"),
        });
        // Before the others, because the list ends at the first one from before the first day
        let all = github.answers.get_mut(PULLS).unwrap().as_array_mut();
        all.unwrap().insert(0, pull);
        for list in ["reviews", "commits"] {
            let path = format!("repos/tidepool/tidepool/pulls/{number}/{list}?per_page=100&page=1");
            github.answers.insert(path, json!([]));
        }
    }

    /// Says from which branch a pull request of the records comes, and into which it goes.
    fn set_branches(github: &mut StandIn, number: u8, base: &str, head: &str, repository: &str) {
        let all = github.answers.get_mut(PULLS).unwrap().as_array_mut();
        let mut all = all.unwrap().iter_mut();
        let pull = all.find(|pull| pull["number"] == number).unwrap();
        pull["base"] = json!({"ref": base});
        pull["head"]["ref"] = json!(head);
        pull["head"]["repo"] = json!({"full_name": repository});
    }

    /// The third pull request comes from the branch `whole`, and a release holds its merge.
    fn records_with_an_outer_pull_request() -> StandIn {
        let mut github = records();
        set_branches(&mut github, 3, "main", "whole", "tidepool/tidepool");
        github
    }

    /// The objects of an event besides the first, each with the qualifier of its link.
    fn links(log: &GitHubLog, id: &str) -> Vec<String> {
        let log = log.to_ocel();
        let mut events = log["events"].as_array().unwrap().iter();
        let event = events.find(|event| event["id"] == format!("tidepool/tidepool{id}"));
        let all = event.unwrap()["relationships"].as_array().unwrap().iter();
        let one = |link: &Value| {
            let text = format!("{} as {}", link["objectId"], link["qualifier"]);
            text.replace("tidepool/tidepool", "").replace('"', "")
        };
        all.skip(1).map(one).collect()
    }

    /// The pull requests that an object of the log is linked to, each with the qualifier.
    fn object_links(log: &GitHubLog, id: &str) -> Vec<String> {
        let log = log.to_ocel();
        let mut objects = log["objects"].as_array().unwrap().iter();
        let object = objects.find(|object| object["id"] == format!("tidepool/tidepool{id}"));
        let all = object.unwrap()["relationships"].as_array().unwrap().iter();
        let one = |link: &Value| {
            let text = format!("{} {}", link["qualifier"], link["objectId"]);
            text.replace("tidepool/tidepool", "").replace('"', "")
        };
        all.map(one).collect()
    }

    const THROUGH_3: &str = "@v1.1.0 as release by way of #3";

    #[test]
    fn a_pull_request_merged_into_the_branch_of_another_one_gets_its_release() {
        let mut github = records_with_an_outer_pull_request();
        // Two steps: the sixth was merged into the branch of the fifth, and that one into `whole`
        add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
        add_pull(&mut github, 6, ("part", "piece"), Some(("08T10:30", "m6")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), [THROUGH_3]);
        assert_eq!(links(&log, "#6/merged"), [THROUGH_3]);
        assert_eq!(links(&log, "#6/opened"), [THROUGH_3]);
        // The log names each step
        assert_eq!(object_links(&log, "#6"), ["merged into the branch of #5"]);
        assert_eq!(object_links(&log, "#5"), ["merged into the branch of #3"]);
        // A release that holds the merge itself is linked as before
        assert_eq!(links(&log, "#3/merged"), ["@v1.1.0 as release"]);
        assert_eq!(object_links(&log, "#3"), Vec::<String>::new());
        assert_eq!(log.notes().len(), 5);
        // The import reads such a log
        let text = log.to_ocel().to_string();
        assert!(EventLog::parse(text.as_bytes(), Some("release")).is_ok());
    }

    #[test]
    fn an_outer_pull_request_that_was_not_merged_gives_no_release() {
        let mut github = records();
        // The fourth one was closed without a merge
        set_branches(&mut github, 4, "main", "dropped", "tidepool/tidepool");
        add_pull(
            &mut github,
            5,
            ("dropped", "part"),
            Some(("11T10:00", "m5")),
        );
        // One that is still open gives none either
        add_pull(&mut github, 6, ("waiting", "idea"), None);
        let open = &mut github.answers.get_mut(PULLS).unwrap()[0];
        open["state"] = json!("open");
        open["closed_at"] = Value::Null;
        add_pull(&mut github, 7, ("idea", "piece"), Some(("11T10:00", "m7")));
        let log = export(&github).unwrap();
        for id in ["#5/merged", "#7/merged"] {
            assert_eq!(links(&log, id), Vec::<String>::new(), "{id}");
        }
        assert_eq!(object_links(&log, "#5"), Vec::<String>::new());
    }

    #[test]
    fn the_outer_pull_request_is_the_first_of_that_branch_that_was_merged_afterwards() {
        let mut github = records_with_an_outer_pull_request();
        // The second pull request came from a branch of the same name, but was merged before
        set_branches(&mut github, 2, "main", "whole", "tidepool/tidepool");
        add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), [THROUGH_3]);

        // Merged in the same second, it still counts, and the lower number comes first
        let mut github = records_with_an_outer_pull_request();
        add_pull(&mut github, 5, ("whole", "part"), Some(("09T10:00", "m5")));
        add_pull(&mut github, 8, ("main", "whole"), Some(("09T10:00", "c1")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), [THROUGH_3]);

        // After the merge of the outer one, the branch belongs to no pull request
        let mut github = records_with_an_outer_pull_request();
        add_pull(&mut github, 5, ("whole", "part"), Some(("09T10:01", "m5")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), Vec::<String>::new());
    }

    #[test]
    fn a_branch_of_another_repository_is_not_the_branch_that_was_merged_into() {
        for repository in [json!({"full_name": "elsewhere/tidepool"}), Value::Null] {
            let mut github = records_with_an_outer_pull_request();
            let third = &mut github.answers.get_mut(PULLS).unwrap()[1];
            third["head"]["repo"] = repository;
            add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
            let log = export(&github).unwrap();
            assert_eq!(links(&log, "#5/merged"), Vec::<String>::new());
        }
    }

    #[test]
    fn a_release_that_holds_the_merge_itself_comes_first() {
        let mut github = records_with_an_outer_pull_request();
        // The fifth was merged into `whole`, and the release v1.0.1 holds that merge
        add_pull(&mut github, 5, ("whole", "part"), Some(("04T09:00", "c1")));
        // The release of the sixth is from before the first day, so the log has none for it
        add_pull(&mut github, 6, ("whole", "piece"), Some(("08T11:00", "c0")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), ["@v1.0.1 as release"]);
        assert_eq!(links(&log, "#6/merged"), Vec::<String>::new());
        assert_eq!(object_links(&log, "#5"), Vec::<String>::new());

        // So it is if the release of the outer one is from before the first day
        let mut github = records();
        add_pull(&mut github, 5, ("main", "whole"), Some(("08T12:00", "c0")));
        add_pull(&mut github, 6, ("whole", "piece"), Some(("08T11:00", "m6")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#6/merged"), Vec::<String>::new());
        // The step is still named, because it was found
        assert_eq!(object_links(&log, "#6"), ["merged into the branch of #5"]);
    }

    #[test]
    fn branches_that_were_merged_into_each_other_end_the_search() {
        let mut github = records();
        add_pull(&mut github, 5, ("one", "other"), Some(("08T11:00", "m5")));
        add_pull(&mut github, 6, ("other", "one"), Some(("08T11:00", "m6")));
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), Vec::<String>::new());
        assert_eq!(links(&log, "#6/merged"), Vec::<String>::new());
        // Each step that was taken is named
        assert_eq!(object_links(&log, "#5"), ["merged into the branch of #6"]);
        assert_eq!(object_links(&log, "#6"), ["merged into the branch of #5"]);
    }

    #[test]
    fn a_step_that_was_not_merged_ends_the_way_to_a_release() {
        let mut github = records_with_an_outer_pull_request();
        // The sixth came from `middle` and went into `whole`, but was closed without a merge
        add_pull(&mut github, 6, ("whole", "middle"), None);
        add_pull(
            &mut github,
            7,
            ("middle", "piece"),
            Some(("08T10:30", "m7")),
        );
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#7/merged"), Vec::<String>::new());
        assert_eq!(object_links(&log, "#7"), Vec::<String>::new());
    }

    #[test]
    fn an_older_release_whose_commits_are_not_known_is_named_for_the_inner_one() {
        let old = format!("{COMMITS}v1.0.0&per_page=100&page=1");
        let mut github = records_with_an_outer_pull_request();
        github.answers.remove(&old);
        add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
        // Merged after that release was published, like the outer one
        assert_eq!(export(&github).unwrap().notes().len(), 5);
        // Merged before it, and the outer one after it
        github.answers.get_mut(PULLS).unwrap()[0]["merged_at"] = json!("2026-01-30T12:00:00Z");
        let log = export(&github).unwrap();
        assert_eq!(links(&log, "#5/merged"), [THROUGH_3]);
        let notes = log.notes();
        assert_eq!(notes.len(), 6, "{notes:?}");
        assert!(notes[5].contains("@v1.0.0"), "{notes:?}");
    }

    #[test]
    fn a_run_of_two_pull_requests_names_the_first_one_through_which_the_release_was_found() {
        let mut github = records_with_an_outer_pull_request();
        // The release v1.1.0 also holds the merge of the eighth, which came from `other`
        add_pull(&mut github, 8, ("main", "other"), Some(("09T09:00", "c2")));
        add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
        add_pull(&mut github, 6, ("other", "piece"), Some(("08T11:00", "m6")));
        let log = export(&github).unwrap();
        assert_eq!(
            links(&log, "#6/merged"),
            ["@v1.1.0 as release by way of #8"]
        );
        // Both have the commit of run 89
        for number in [5, 6] {
            set_pull_commits(&mut github, number, ["shared".to_owned()].into_iter());
        }
        let runs = github.answers.get_mut(RUNS).unwrap()["workflow_runs"].as_array_mut();
        let mut runs = runs.unwrap().iter_mut();
        runs.find(|run| run["id"] == 89).unwrap()["head_sha"] = json!("shared");
        let log = export(&github).unwrap();
        let of_run = links(&log, "/actions/runs/89/attempts/1");
        assert_eq!(
            of_run,
            [
                "#6 as pull request",
                "/actions/runs/89 as workflow run",
                THROUGH_3
            ]
        );
    }

    #[test]
    fn a_run_shows_whether_its_release_was_found_through_an_outer_pull_request() {
        let mut github = records_with_an_outer_pull_request();
        add_pull(&mut github, 5, ("whole", "part"), Some(("08T11:00", "m5")));
        let runs = github.answers.get_mut(RUNS).unwrap()["workflow_runs"].as_array_mut();
        let runs = runs.unwrap();
        // Run 89 ran on the merge of the fifth, which only that pull request has
        (runs.iter_mut().find(|run| run["id"] == 89).unwrap())["head_sha"] = json!("m5");
        let log = export(&github).unwrap();
        let of_run = links(&log, "/actions/runs/89/attempts/1");
        assert_eq!(of_run, ["/actions/runs/89 as workflow run", THROUGH_3]);
        // Run 91 ran on a commit of the third, and the release holds the merge of that one
        set_pull_commits(&mut github, 5, ["h3".to_owned()].into_iter());
        let log = export(&github).unwrap();
        let of_run = links(&log, "/actions/runs/91/attempts/1");
        assert_eq!(
            of_run,
            [
                "#5 as pull request",
                "/actions/runs/91 as workflow run",
                "@v1.1.0 as release"
            ]
        );
    }

    #[test]
    fn the_commits_of_a_release_are_read_until_those_of_an_earlier_one() {
        let mut github = records();
        let page = |number| format!("{COMMITS}v1.1.0&per_page=100&page={number}");
        set_commits(&mut github, "v1.1.0", &[("c3", &["c2"])]);
        // The second page ends the search, and the third is there but not needed
        let next = json!([{"sha": "c2", "parents": [{"sha": "c1"}]}]);
        github.answers.insert(page(2), next);
        github.answers.insert(page(3), json!([]));
        let log = export(&github).unwrap();
        assert!(has(&log, "03-09T10:00 #3/merged #3 @v1.1.0"));
        assert!(has(&log, "03-04T10:00 #2/merged #2 @v1.0.1"));
        let asked = github.asked.borrow();
        assert!(asked.contains(&page(2)) && !asked.contains(&page(3)));
    }

    #[test]
    fn a_run_belongs_to_the_release_of_its_tag_and_not_to_another_of_the_same_commit() {
        let mut github = records();
        // v1.1.0 is made from the commit of v1.0.1
        set_commits(&mut github, "v1.1.0", &[("c1", &["c0"]), ("c0", &[])]);
        let runs = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
        github.answers.get_mut(runs).unwrap()["workflow_runs"][2]["head_sha"] = json!("c1");
        let log = export(&github).unwrap();
        assert!(has(
            &log,
            "03-10T11:50 /actions/runs/90/attempts/2 #2 /actions/runs/90 @v1.1.0"
        ));

        // Of a push on another commit nobody knows whether it was the tag or a branch of that name
        let mut github = records();
        github.answers.get_mut(runs).unwrap()["workflow_runs"][2]["head_sha"] = json!("h2");
        let log = export(&github).unwrap();
        assert!(has(
            &log,
            "03-10T11:50 /actions/runs/90/attempts/2 #2 /actions/runs/90 @v1.0.1"
        ));
        let note = "left out: 1 x link to a release, of a run that a push";
        assert!(log.notes().iter().any(|found| found.starts_with(note)));
    }

    #[test]
    fn a_repository_goes_by_the_name_that_github_gives() {
        let mut github = records();
        let answer = json!({"full_name": "tidepool/tidepool"});
        github.answers.insert("repos/old/name".to_owned(), answer);
        let since = "2026-03-01T00:00:00Z".parse().unwrap();
        let both = ["old/name", "tidepool/tidepool"].map(|name| name.parse().unwrap());
        let log = export_github(&github, &both, since).unwrap().to_ocel();
        assert_eq!(log, export(&github).unwrap().to_ocel());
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
        // It is so whatever commit the tag has now
        run["event"] = json!("release");
        run["head_sha"] = json!("c7");
        let log = export(&github).unwrap().to_ocel();
        let text = log.to_string();
        assert!(text.contains("\"Run the workflow release.yml\""), "{text}");
        assert!(!text.to_lowercase().contains("invented"));
        // A run that the publication started belongs to the release
        let expected = "03-10T11:50 /actions/runs/90/attempts/2 /actions/runs/90 @v1.1.0";
        assert!(events(&log).contains(&expected.to_owned()));

        // GitHub gives the path of its file as the name of a workflow without one
        let unnamed = json!({"workflows": [{"id": 2, "name": ".github/workflows/release.yml"}]});
        github.answers.insert(workflows.to_owned(), unnamed);
        let log = export(&github).unwrap().to_ocel().to_string();
        assert!(log.contains("\"Run the workflow release.yml\""), "{log}");
        for name in [Value::Null, json!(""), json!(" ")] {
            let unnamed = json!({"workflows": [{"id": 2, "name": name}]});
            github.answers.insert(workflows.to_owned(), unnamed);
            let log = export(&github).unwrap().to_ocel().to_string();
            assert!(log.contains("\"Run the workflow release.yml\""), "{log}");
        }
    }

    #[test]
    fn events_of_one_second_keep_the_order_of_the_work() {
        let mut github = records();
        github.answers.get_mut(PULLS).unwrap()[1]["merged_at"] = json!("2026-03-09T09:00:00Z");
        github.answers.get_mut(PULLS).unwrap()[1]["user"] = Value::Null;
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
        // GitHub shows many of these accounts as one, with the name ghost
        let ghost = json!({"id": 10137, "login": "ghost", "type": "User"});
        github.answers.get_mut(PULLS).unwrap()[1]["user"] = ghost.clone();
        let reviews = "repos/tidepool/tidepool/pulls/3/reviews?per_page=100&page=1";
        github.answers.get_mut(reviews).unwrap()[1]["user"] = ghost;
        let log = export(&github).unwrap().to_ocel();
        let review = attributes(&log, "tidepool/tidepool#3/review/32");
        assert_eq!((review["by"], review["by_author"]), ("unknown", "unknown"));
    }

    #[test]
    fn a_tag_is_written_as_a_part_of_an_address() {
        let mut github = records();
        let releases = "repos/tidepool/tidepool/releases?per_page=100&page=1";
        github.answers.get_mut(releases).unwrap()[1]["tag_name"] = json!("a/ü?");
        export(&github).unwrap();
        let asked = github.asked.borrow().join(" ");
        let expected = format!("{COMMITS}a%2F%C3%BC%3F&per_page");
        assert!(asked.contains(&expected), "{asked}");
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
        let mut github = records();
        let runs = "repos/tidepool/tidepool/actions/runs?per_page=100&page=1";
        github.answers.insert(runs.to_owned(), json!([]));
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
