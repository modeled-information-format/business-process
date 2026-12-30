//! GitHub records as an event log: pull requests, workflow runs and releases of repositories.

mod error;
mod log;

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::Value;

pub use error::GitHubError;
pub use log::GitHubLog;
use log::{Kind, NewEvent};

/// The most items that GitHub gives on one page.
const PAGE: usize = 100;

/// Where the records come from: GitHub, or a stand-in in a test.
pub trait GitHub {
    /// The answer to a read request, for a path such as `repos/tidepool/tidepool/releases`.
    ///
    /// # Errors
    ///
    /// Fails if GitHub does not answer, or refuses.
    fn get(&self, path: &str) -> Result<Value, GitHubError>;
}

/// The name of a repository, as `owner/name`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Repository(String);

impl std::str::FromStr for Repository {
    type Err = GitHubError;

    fn from_str(text: &str) -> Result<Self, GitHubError> {
        let is_name = |part: &str| {
            let signs = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
            !part.is_empty() && !matches!(part, "." | "..") && part.chars().all(signs)
        };
        match text.split_once('/') {
            Some((owner, name)) if is_name(owner) && is_name(name) => Ok(Self(text.to_owned())),
            _ => Err(GitHubError::Name {
                name: text.to_owned(),
            }),
        }
    }
}

/// Reads the records of the repositories that changed at `since` or later, and makes a log of them.
///
/// # Errors
///
/// Fails if one request fails, because a log with a part missing would give wrong counts.
pub fn export_github(
    github: &dyn GitHub,
    repositories: &[Repository],
    since: Timestamp,
) -> Result<GitHubLog, GitHubError> {
    let mut log = GitHubLog::default();
    // GitHub takes capitals and small letters in these names as the same
    let each_once: BTreeMap<String, &Repository> = (repositories.iter())
        .map(|repository| (repository.0.to_lowercase(), repository))
        .collect();
    for repository in each_once.into_values() {
        let reader = Reader {
            github,
            repository: &repository.0,
            since,
        };
        let releases = reader.releases(&mut log)?;
        let pulls = reader.pull_requests(&releases, &mut log)?;
        reader.workflow_runs(&releases, &pulls, &mut log)?;
    }
    Ok(log)
}

struct Reader<'a> {
    github: &'a dyn GitHub,
    repository: &'a str,
    since: Timestamp,
}

/// The releases of a repository: the object of each tag, and of each commit the first release that
/// holds it.
#[derive(Default)]
struct Releases {
    by_tag: BTreeMap<String, String>,
    by_commit: BTreeMap<String, String>,
}

/// What a workflow run belongs to by its commit: pull requests, and the releases that hold them.
type Pulls = BTreeMap<String, BTreeSet<String>>;

impl Reader<'_> {
    /// Every item of a list, up to the first one that `is_old` says is too old. GitHub gives the
    /// newest first. An item that moves to the next page while the list is read counts once.
    fn list(
        &self,
        path: &str,
        part: Option<&str>,
        is_old: impl Fn(&Value) -> bool,
    ) -> Result<Vec<Value>, GitHubError> {
        let mut all = Vec::new();
        let mut seen = BTreeSet::new();
        for page in 1.. {
            let sign = if path.contains('?') { '&' } else { '?' };
            let path = format!(
                "repos/{}/{path}{sign}per_page={PAGE}&page={page}",
                self.repository
            );
            let answer = self.github.get(&path)?;
            let items = part.map_or(&answer, |part| &answer[part]);
            let items = items.as_array().ok_or(GitHubError::Form { path })?;
            let new: Vec<&Value> = items.iter().take_while(|item| !is_old(item)).collect();
            let is_last = new.len() < PAGE;
            let mut is_first =
                |item: &Value| seen.insert(["id", "sha"].map(|n| item[n].to_string()));
            all.extend(new.into_iter().filter(|item| is_first(item)).cloned());
            if is_last {
                break;
            }
        }
        Ok(all)
    }

    /// Whether the time with this name is before the first one asked for. A missing time is not.
    fn is_before(&self, item: &Value, name: &str) -> bool {
        time(&item[name]).is_some_and(|time| time < self.since)
    }

    fn releases(&self, log: &mut GitHubLog) -> Result<Releases, GitHubError> {
        let mut found = Releases::default();
        let all = self.list("releases", None, |_| false)?;
        let (drafts, mut published): (Vec<_>, Vec<_>) =
            (all.iter()).partition(|r| r["draft"] == Value::Bool(true));
        log.left_out(drafts.len(), "draft release");
        published.sort_by_key(|r| time(&r["published_at"]));
        let mut before = None;
        for release in published {
            let tag = text(release, "tag_name");
            let object = format!("{}@{tag}", self.repository);
            // Also for the releases that are too old, so that a later one does not claim their
            // commits when an older line gets a release in between
            let (commits, gap) = self.new_commits(before.replace(tag), tag)?;
            for commit in &commits {
                let first = found.by_commit.entry(text(commit, "sha").to_owned());
                first.or_insert_with(|| object.clone());
            }
            if self.is_before(release, "published_at") {
                continue;
            }
            log.object(&object, Kind::Release);
            if let Some(gap) = gap {
                log.note(format!(
                    "{object}: {gap}, so its pull requests are not known"
                ));
            }
            log.event(NewEvent {
                id: format!("{object}/published"),
                activity: "Publish the release",
                rank: 4,
                time: &release["published_at"],
                source: text(release, "html_url"),
                attributes: vec![
                    ("repository", self.repository.to_owned()),
                    ("prerelease", release["prerelease"].to_string()),
                ],
                objects: &[object.clone()].into(),
            });
            found.by_tag.insert(tag.to_owned(), object);
        }
        Ok(found)
    }

    /// The commits of a release that the one before it does not have, or why they are not known.
    fn new_commits(
        &self,
        earlier: Option<&str>,
        tag: &str,
    ) -> Result<(Vec<Value>, Option<String>), GitHubError> {
        let Some(earlier) = earlier else {
            return Ok((Vec::new(), Some("the first release".to_owned())));
        };
        let path = format!("compare/{}...{}", encoded(earlier), encoded(tag));
        match self.list(&path, Some("commits"), |_| false) {
            Err(GitHubError::NotFound { .. } | GitHubError::Failed { .. }) => {
                let gap = format!("GitHub cannot compare it with {earlier}");
                Ok((Vec::new(), Some(gap)))
            },
            commits => Ok((commits?, None)),
        }
    }

    fn pull_requests(
        &self,
        releases: &Releases,
        log: &mut GitHubLog,
    ) -> Result<Pulls, GitHubError> {
        let mut found = Pulls::new();
        let path = "pulls?state=all&sort=updated&direction=desc";
        for pull in self.list(path, None, |p| self.is_before(p, "updated_at"))? {
            let object = format!("{}#{}", self.repository, pull["number"]);
            log.object(&object, Kind::PullRequest);
            let is_merged = !pull["merged_at"].is_null();
            let merged = is_merged.then(|| text(&pull, "merge_commit_sha"));
            let of_merge = merged.and_then(|commit| releases.by_commit.get(commit));
            let mut objects = BTreeSet::from([object.clone()]);
            // A release from before the first day is not in the log
            let is_in_log = |release: &&String| releases.by_tag.values().any(|r| r == *release);
            objects.extend(of_merge.filter(is_in_log).cloned());
            let commits = merged.into_iter().chain([text(&pull["head"], "sha")]);
            for commit in commits.filter(|commit| !commit.is_empty()) {
                let pulls = found.entry(commit.to_owned()).or_default();
                pulls.extend(objects.iter().cloned());
            }
            self.pull_request(&pull, &object, &objects, log);
            self.reviews(&pull, &object, &objects, log)?;
        }
        Ok(found)
    }

    fn pull_request(
        &self,
        pull: &Value,
        object: &str,
        objects: &BTreeSet<String>,
        log: &mut GitHubLog,
    ) {
        let end = if !pull["merged_at"].is_null() {
            Some(("merged", "Merge the pull request", "merged_at"))
        } else if text(pull, "state") == "closed" {
            let activity = "Close the pull request without a merge";
            Some(("closed", activity, "closed_at"))
        } else {
            None
        };
        // GitHub does not say in this list who merged or closed it
        let start = ("opened", "Open the pull request", "created_at");
        for (what, activity, name) in std::iter::once(start).chain(end) {
            let mut attributes = vec![("repository", self.repository.to_owned())];
            let by = (what == "opened").then(|| ("by", kind_of(&pull["user"])));
            attributes.extend(by);
            log.event(NewEvent {
                id: format!("{object}/{what}"),
                activity,
                rank: if what == "opened" { 0 } else { 3 },
                time: &pull[name],
                source: text(pull, "html_url"),
                attributes,
                objects,
            });
        }
    }

    fn reviews(
        &self,
        pull: &Value,
        object: &str,
        objects: &BTreeSet<String>,
        log: &mut GitHubLog,
    ) -> Result<(), GitHubError> {
        let path = format!("pulls/{}/reviews", pull["number"]);
        let all = self.list(&path, None, |_| false)?;
        let (open, sent): (Vec<_>, Vec<_>) =
            (all.iter()).partition(|review| text(review, "state") == "PENDING");
        log.left_out(open.len(), "review that is not submitted");
        for review in sent {
            let by = &review["user"]["id"];
            let author = &pull["user"]["id"];
            let is_own = if by.is_null() || author.is_null() {
                "unknown".to_owned()
            } else {
                (by == author).to_string()
            };
            log.event(NewEvent {
                id: format!("{object}/review/{}", review["id"]),
                activity: "Review the pull request",
                rank: 2,
                time: &review["submitted_at"],
                source: text(review, "html_url"),
                attributes: vec![
                    ("repository", self.repository.to_owned()),
                    ("result", text(review, "state").to_lowercase()),
                    ("by", kind_of(&review["user"])),
                    ("by_author", is_own),
                ],
                objects,
            });
        }
        Ok(())
    }

    fn workflow_runs(
        &self,
        releases: &Releases,
        pulls: &Pulls,
        log: &mut GitHubLog,
    ) -> Result<(), GitHubError> {
        // Without GitHub's own filter by date, because with it GitHub gives the first 1000 only
        let runs = self.list("actions/runs", Some("workflow_runs"), |run| {
            self.is_before(run, "created_at")
        })?;
        let workflows = self.list("actions/workflows", Some("workflows"), |_| false)?;
        let names: BTreeMap<String, &str> = (workflows.iter())
            .map(|workflow| (workflow["id"].to_string(), text(workflow, "name")))
            .collect();
        for run in runs {
            // Not the name of the run, which can hold titles, branches and logins
            let of_file = text(&run, "path").split('@').next().unwrap_or_default();
            let name = names.get(&run["workflow_id"].to_string()).copied();
            let name = name.unwrap_or_else(|| of_file.rsplit('/').next().unwrap_or_default());
            let activity = format!("Run the workflow {name}");
            let object = format!("{}/actions/runs/{}", self.repository, run["id"]);
            log.object(&object, Kind::WorkflowRun);
            let of_commit = pulls.get(text(&run, "head_sha"));
            // For a run that a tag or a release started, GitHub gives the tag as the branch
            let of_tag = (releases.by_tag.get(text(&run, "head_branch")))
                .filter(|_| matches!(text(&run, "event"), "push" | "release"));
            let mut objects = BTreeSet::from([object.clone()]);
            objects.extend(of_commit.into_iter().flatten().chain(of_tag).cloned());
            let last = run["run_attempt"].as_u64().unwrap_or(1);
            for number in 1..last {
                let path = format!("repos/{object}/attempts/{number}");
                let attempt = match self.github.get(&path) {
                    Err(GitHubError::NotFound { .. }) => Value::Null,
                    answer => answer?,
                };
                self.attempt(&activity, &run, (number, &attempt), &objects, log);
            }
            self.attempt(&activity, &run, (last, &run), &objects, log);
        }
        Ok(())
    }

    /// One attempt of a run: the first one, or a later one if a person or program ran it again.
    fn attempt(
        &self,
        activity: &str,
        run: &Value,
        (number, attempt): (u64, &Value),
        objects: &BTreeSet<String>,
        log: &mut GitHubLog,
    ) {
        if attempt.is_null() {
            log.left_out(1, "earlier attempt that GitHub no longer has");
            return;
        }
        if text(attempt, "status") != "completed" {
            log.left_out(1, "workflow run that has not finished");
            return;
        }
        let mut attributes = vec![
            ("repository", self.repository.to_owned()),
            ("result", text(attempt, "conclusion").to_owned()),
            ("trigger", text(attempt, "event").to_owned()),
            ("attempt", number.to_string()),
        ];
        let started = time(&attempt["run_started_at"]);
        attributes.extend(started.map(|started| ("started", started.to_string())));
        log.event(NewEvent {
            id: format!(
                "{}/actions/runs/{}/attempts/{number}",
                self.repository, run["id"]
            ),
            activity,
            rank: 1,
            time: &attempt["updated_at"],
            source: &format!("{}/attempts/{number}", text(run, "html_url")),
            attributes,
            objects,
        });
    }
}

/// Whether a person or a program did it. The name stays out of the log.
fn kind_of(user: &Value) -> String {
    match text(user, "type") {
        "User" => "person",
        "Bot" => "program",
        _ => "unknown",
    }
    .to_owned()
}

fn text<'a>(item: &'a Value, name: &str) -> &'a str {
    item[name].as_str().unwrap_or_default()
}

fn time(value: &Value) -> Option<Timestamp> {
    value.as_str()?.parse().ok()
}

/// A tag as a part of an address.
fn encoded(tag: &str) -> String {
    let mut shown = String::new();
    for byte in tag.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            shown.push(char::from(byte));
        } else {
            shown.extend(["%", &crate::log::hex(&[byte]).to_uppercase()]);
        }
    }
    shown
}
