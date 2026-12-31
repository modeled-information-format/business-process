//! GitHub records as an event log: pull requests, workflow runs and releases of repositories.

mod error;
mod log;

use std::collections::{BTreeMap, BTreeSet};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

pub use error::GitHubError;
pub use log::GitHubLog;
use log::{Kind, Links, NewEvent};

/// The most items that GitHub gives on one page.
const PAGE: usize = 100;

/// The most commits of a pull request that GitHub gives, on all pages together.
const COMMITS: usize = 250;

/// The longest time from the start of a run to its last change for which the list of runs is
/// believed.
const BELIEVED: SignedDuration = SignedDuration::from_hours(1);

/// What GitHub answers.
#[derive(Clone, Debug)]
pub struct Answer {
    /// The answer itself.
    pub body: Value,
    /// Whether GitHub says that another page follows. A page that is not full can have one.
    pub has_next: bool,
}

/// Where the records come from: GitHub, or a stand-in in a test.
pub trait GitHub {
    /// The answer to a read request, for a path such as `repos/tidepool/tidepool/releases`.
    ///
    /// # Errors
    ///
    /// Fails if GitHub does not answer, or refuses.
    fn get(&self, path: &str) -> Result<Answer, GitHubError>;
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
    // GitHub also finds a repository by other capitals and by a former name, so go by its own name
    let mut names = BTreeSet::new();
    for Repository(name) in repositories {
        let path = format!("repos/{name}");
        let answer = github.get(&path)?.body;
        let name: Result<Repository, _> = text(&answer, "full_name").parse();
        names.insert(name.map_err(|_| GitHubError::Form { path })?);
    }
    for Repository(name) in &names {
        let reader = Reader {
            github,
            repository: name,
            since,
        };
        let releases = reader.releases(&mut log)?;
        let pulls = reader.pull_requests(&releases, &mut log)?;
        reader.workflow_runs(&releases, &pulls, &mut log)?;
    }
    Ok(log)
}

/// One page of a list.
struct Page {
    items: Vec<Value>,
    /// Whether another page follows.
    has_next: bool,
    /// How many items GitHub counts on all pages, if it says so.
    total: Option<u64>,
}

struct Reader<'a> {
    github: &'a dyn GitHub,
    repository: &'a str,
    since: Timestamp,
}

/// The releases of a repository.
#[derive(Default)]
struct Releases {
    /// The commit and the object of each release in the log, by its tag. The commit is empty if it
    /// is not known.
    by_tag: BTreeMap<String, (String, String)>,
    /// For each commit, the first published release that holds it.
    by_commit: BTreeMap<String, String>,
    /// The releases from before the first day whose commits are not known: when each was
    /// published, and the note about it.
    gaps: Vec<(Option<Timestamp>, String)>,
}

impl Releases {
    /// The release that started a run, by its publication or by the push of its tag.
    fn of_run(&self, run: &Value, log: &mut GitHubLog) -> Option<&String> {
        // GitHub gives the tag as the branch
        let (commit, object) = self.by_tag.get(text(run, "head_branch"))?;
        match text(run, "event") {
            "release" => Some(object),
            "push" if commit == text(run, "head_sha") => Some(object),
            // The note about the release says that its commit is not known
            "push" if commit.is_empty() => None,
            "push" => {
                // The tag was moved, or a branch has the same name. GitHub does not say which
                log.left_out(
                    1,
                    "link to a release, of a run that a push to the name of its tag started on another commit",
                );
                None
            },
            _ => None,
        }
    }
}

/// What a workflow run belongs to by its commit: pull requests, and the releases that hold them.
type Pulls = BTreeMap<String, Links>;

/// Adds a link to an object. One that was found without another pull request stays so. Of two
/// pull requests through which it was found, the first by its name stays.
fn link(links: &mut Links, object: &str, through: Option<&String>) {
    let both = |found: &mut Option<String>| {
        let pulls = found.take().zip(through.cloned());
        *found = pulls.map(|(one, other)| one.min(other));
    };
    let new = links.entry(object.to_owned()).and_modify(both);
    new.or_insert_with(|| through.cloned());
}

fn link_all<'a>(
    links: &mut Links,
    all: impl IntoIterator<Item = (&'a String, &'a Option<String>)>,
) {
    for (object, through) in all {
        link(links, object, through.as_ref());
    }
}

/// For the name of a branch, the pull requests from it that were merged: when, the number, and
/// the pull request.
type Merged<'a> = BTreeMap<&'a str, Vec<(Timestamp, Option<u64>, &'a Value)>>;

/// The pull request into whose branch this one was merged: the first one from that branch that
/// was merged at the same time or later.
fn outer_of<'a>(inner: &Value, all: &Merged<'a>) -> Option<&'a Value> {
    let merged = time(&inner["merged_at"])?;
    let of_branch = all.get(text(&inner["base"], "ref"))?.iter();
    let later =
        of_branch.filter(|(at, _, pull)| *at >= merged && pull["number"] != inner["number"]);
    later
        .min_by_key(|(at, number, _)| (*at, *number))
        .map(|(.., pull)| *pull)
}

impl Reader<'_> {
    /// Every item of a list, up to the first one that `is_old` says is too old. GitHub gives the
    /// newest first. An item that moves to the next page while the list is read counts once.
    fn list(&self, path: &str, is_old: impl Fn(&Value) -> bool) -> Result<Vec<Value>, GitHubError> {
        Ok(self.counted_list(path, None, is_old)?.0)
    }

    /// The same for a list that is a part of the answer, and how many items GitHub counts in it if
    /// it gave fewer, although none was too old.
    fn counted_list(
        &self,
        path: &str,
        part: Option<&str>,
        is_old: impl Fn(&Value) -> bool,
    ) -> Result<(Vec<Value>, Option<u64>), GitHubError> {
        let mut all = Vec::new();
        let mut seen = BTreeSet::new();
        let mut counted = None;
        for page in 1.. {
            let Page {
                items,
                has_next,
                total,
            } = self.page(path, part, page)?;
            // Later pages can count items that came while the list is read
            counted = counted.or(total);
            let new = items.iter().take_while(|item| !is_old(item));
            let is_cut = new.clone().count() < items.len();
            let is_last = !has_next || is_cut;
            let mut is_first =
                |item: &Value| seen.insert(["id", "sha"].map(|n| item[n].to_string()));
            all.extend(new.filter(|item| is_first(item)).cloned());
            if is_last {
                counted = counted.filter(|_| !is_cut);
                break;
            }
        }
        let given = u64::try_from(all.len()).unwrap_or(u64::MAX);
        Ok((all, counted.filter(|counted| *counted > given)))
    }

    /// One page of a list.
    fn page(&self, path: &str, part: Option<&str>, page: usize) -> Result<Page, GitHubError> {
        let sign = if path.contains('?') { '&' } else { '?' };
        let path = format!(
            "repos/{}/{path}{sign}per_page={PAGE}&page={page}",
            self.repository
        );
        let mut answer = self.github.get(&path)?;
        let total = answer.body["total_count"].as_u64();
        let items = match part {
            Some(part) => (answer.body.get_mut(part)).map_or(Value::Null, Value::take),
            None => answer.body,
        };
        match items {
            Value::Array(items) => Ok(Page {
                items,
                has_next: answer.has_next,
                total,
            }),
            _ => Err(GitHubError::Form { path }),
        }
    }

    /// Whether the time with this name is before the first one asked for. A missing time is not.
    fn is_before(&self, item: &Value, name: &str) -> bool {
        time(&item[name]).is_some_and(|time| time < self.since)
    }

    fn releases(&self, log: &mut GitHubLog) -> Result<Releases, GitHubError> {
        let mut found = Releases::default();
        let all = self.list("releases", |_| false)?;
        let (drafts, mut published): (Vec<_>, Vec<_>) =
            (all.iter()).partition(|r| r["draft"] == Value::Bool(true));
        log.left_out(drafts.len(), "draft release");
        published.sort_by_key(|r| (time(&r["published_at"]), r["id"].as_u64()));
        for release in published {
            let is_old = self.is_before(release, "published_at");
            let tag = text(release, "tag_name");
            let object = format!("{}@{tag}", self.repository);
            // Also for the releases that are too old, so that a later one does not get their commits
            let published = time(&release["published_at"]);
            let gap = match self.new_commits(tag, published, &found.by_commit) {
                Ok((commit, Some(new))) => {
                    let new = new.into_iter().map(|commit| (commit, object.clone()));
                    found.by_commit.extend(new);
                    Ok(commit)
                },
                Ok((commit, None)) => Err((commit, "its tag was moved after it was published")),
                Err(GitHubError::NotFound { .. } | GitHubError::Failed { .. }) => {
                    let reason = "GitHub did not give the commits of its tag";
                    Err((String::new(), reason))
                },
                Err(error) => return Err(error),
            };
            let (commit, note) = match gap {
                Ok(commit) => (commit, None),
                Err((commit, reason)) => (
                    commit,
                    Some(format!(
                        "{object}: {reason}, so its pull requests are not known, and a later release may have them"
                    )),
                ),
            };
            if is_old {
                found.gaps.extend(note.map(|note| (published, note)));
                continue;
            }
            if let Some(note) = note {
                log.note(note);
            }
            log.object(&object, Kind::Release);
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
                objects: &Links::from([(object.clone(), None)]),
            });
            found.by_tag.insert(tag.to_owned(), (commit, object));
        }
        Ok(found)
    }

    /// The commit of a tag, and all commits that it holds and that are not `known` yet.
    ///
    /// What is known always holds the commits before it as well, so the reading ends there. If the
    /// commit is younger than the release, the tag was moved, and what it held is not known.
    fn new_commits(
        &self,
        tag: &str,
        published: Option<Timestamp>,
        known: &BTreeMap<String, String>,
    ) -> Result<(String, Option<BTreeSet<String>>), GitHubError> {
        let path = format!("commits?sha=refs%2Ftags%2F{}", encoded(tag));
        let mut commit = None;
        let mut is_moved = false;
        let mut parents: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut new = BTreeSet::new();
        // Commits that the tag holds, but that no page has shown yet
        let mut awaited = Vec::new();
        for page in 1.. {
            let Page {
                items, has_next, ..
            } = self.page(&path, None, page)?;
            for item in &items {
                let of_item = item["parents"].as_array().into_iter().flatten();
                let of_item = of_item.map(|parent| text(parent, "sha").to_owned());
                parents.insert(text(item, "sha").to_owned(), of_item.collect());
            }
            if commit.is_none() {
                // The newest one is that of the tag
                commit = items.first().map(|item| text(item, "sha").to_owned());
                awaited.extend(commit.clone());
                let made = items.first();
                let made = made.and_then(|item| time(&item["commit"]["committer"]["date"]));
                is_moved = made
                    .zip(published)
                    .is_some_and(|(made, published)| made > published);
            }
            if is_moved {
                return Ok((commit.unwrap_or_default(), None));
            }
            awaited = follow(awaited, &parents, known, &mut new);
            if awaited.is_empty() || !has_next {
                break;
            }
        }
        match commit {
            Some(commit) if awaited.is_empty() => Ok((commit, Some(new))),
            // A part of the history is missing
            _ => Err(GitHubError::Form { path }),
        }
    }

    fn pull_requests(
        &self,
        releases: &Releases,
        log: &mut GitHubLog,
    ) -> Result<Pulls, GitHubError> {
        let mut found = Pulls::new();
        let mut in_doubt = BTreeSet::new();
        let path = "pulls?state=all&sort=updated&direction=desc";
        let all = self.list(path, |p| self.is_before(p, "updated_at"))?;
        let outer = self.merged_by_branch(&all);
        for pull in &all {
            let object = self.object_of(pull);
            log.object(&object, Kind::PullRequest);
            let is_merged = !pull["merged_at"].is_null();
            let merged = is_merged.then(|| text(pull, "merge_commit_sha"));
            let of_merge = merged.and_then(|commit| releases.by_commit.get(commit));
            // If no release holds the merge, the pull request may have been merged into the branch
            // of another one
            let through = (is_merged && of_merge.is_none())
                .then(|| self.release_through(pull, &outer, releases, log));
            let (of_merge, through) = match through.flatten() {
                Some((release, outer)) => (Some(release), Some(outer)),
                None => (of_merge, None),
            };
            let mut objects = Links::from([(object.clone(), None)]);
            // A release from before the first day is not in the log
            let is_in_log =
                |release: &&String| (releases.by_tag.values()).any(|(_, r)| r == *release);
            let of_merge = of_merge.filter(is_in_log);
            if of_merge.is_some() {
                // An older release may have been the first to hold it. That goes by the merge of
                // this pull request, also if the release was found through another one
                let merged = time(&pull["merged_at"]);
                let older = (releases.gaps.iter()).filter(|(published, _)| merged <= *published);
                in_doubt.extend(older.map(|(_, note)| note));
            }
            objects.extend(of_merge.map(|release| (release.clone(), through)));
            let own = self.commits(pull, &object, log)?;
            let own = own.iter().map(|commit| text(commit, "sha"));
            let ends = merged.into_iter().chain([text(&pull["head"], "sha")]);
            for commit in ends.chain(own).filter(|commit| !commit.is_empty()) {
                link_all(found.entry(commit.to_owned()).or_default(), &objects);
            }
            self.pull_request(pull, &object, &objects, log);
            self.reviews(pull, &object, &objects, log)?;
        }
        for note in in_doubt {
            log.note(note.clone());
        }
        Ok(found)
    }

    fn object_of(&self, pull: &Value) -> String {
        format!("{}#{}", self.repository, pull["number"])
    }

    /// The release of a merged pull request whose merge no release holds: that of the pull request
    /// into whose branch it was merged, also over several steps, and the pull request whose merge
    /// the release holds. Each step is written to the log.
    fn release_through<'a>(
        &self,
        pull: &Value,
        all: &Merged<'_>,
        releases: &'a Releases,
        log: &mut GitHubLog,
    ) -> Option<(&'a String, String)> {
        let mut seen = BTreeSet::new();
        let mut inner = pull;
        // Two branches can be merged into each other in one second
        while seen.insert(inner["number"].as_u64()) {
            let outer = outer_of(inner, all)?;
            log.step(self.object_of(inner), self.object_of(outer));
            let release = releases.by_commit.get(text(outer, "merge_commit_sha"));
            if let Some(release) = release {
                return Some((release, self.object_of(outer)));
            }
            inner = outer;
        }
        None
    }

    /// The merged pull requests whose branch is in this repository, by the name of that branch.
    fn merged_by_branch<'a>(&self, all: &'a [Value]) -> Merged<'a> {
        let mut found = Merged::new();
        for pull in all {
            let is_here = text(&pull["head"]["repo"], "full_name") == self.repository;
            let merged = time(&pull["merged_at"]).filter(|_| is_here);
            let branch = text(&pull["head"], "ref");
            if let Some(merged) = merged.filter(|_| !branch.is_empty()) {
                let of_branch: &mut Vec<_> = found.entry(branch).or_default();
                of_branch.push((merged, pull["number"].as_u64(), pull));
            }
        }
        found
    }

    /// The commits of a pull request, also those before the last one: a check that failed first and
    /// passed later ran on two of them.
    fn commits(
        &self,
        pull: &Value,
        object: &str,
        log: &mut GitHubLog,
    ) -> Result<Vec<Value>, GitHubError> {
        let path = format!("pulls/{}/commits", pull["number"]);
        let all = self.list(&path, |_| false)?;
        if all.len() >= COMMITS {
            log.note(format!(
                "{object}: GitHub gives no more than {COMMITS} commits of a pull request, so runs on its other commits may lack their link to it"
            ));
        }
        Ok(all)
    }

    fn pull_request(&self, pull: &Value, object: &str, objects: &Links, log: &mut GitHubLog) {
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
        objects: &Links,
        log: &mut GitHubLog,
    ) -> Result<(), GitHubError> {
        let path = format!("pulls/{}/reviews", pull["number"]);
        let all = self.list(&path, |_| false)?;
        let (open, sent): (Vec<_>, Vec<_>) =
            (all.iter()).partition(|review| text(review, "state") == "PENDING");
        log.left_out(open.len(), "review that is not submitted");
        for review in sent {
            let by = &review["user"]["id"];
            let author = &pull["user"]["id"];
            let is_own = if is_gone(by) || is_gone(author) {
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
        let is_old = |run: &Value| self.is_before(run, "created_at");
        let (runs, counted) = self.counted_list("actions/runs", Some("workflow_runs"), is_old)?;
        if let Some(counted) = counted {
            log.note(format!(
                "{}: GitHub counts {counted} workflow runs, but gave only {} of them",
                self.repository,
                runs.len()
            ));
        }
        let (workflows, _) =
            self.counted_list("actions/workflows", Some("workflows"), |_| false)?;
        let names: BTreeMap<String, &str> = (workflows.iter())
            .map(|workflow| (workflow["id"].to_string(), text(workflow, "name")))
            .collect();
        for run in runs {
            // Not the name of the run, which can hold titles, branches and logins
            let of_file = text(&run, "path").split('@').next().unwrap_or_default();
            // For a workflow without a name, GitHub gives the path of its file, or nothing
            let name = (names.get(&run["workflow_id"].to_string()).copied())
                .filter(|name| !name.trim().is_empty() && *name != of_file)
                .unwrap_or_else(|| of_file.rsplit('/').next().unwrap_or_default());
            let activity = format!("Run the workflow {name}");
            let object = format!("{}/actions/runs/{}", self.repository, run["id"]);
            log.object(&object, Kind::WorkflowRun);
            let of_commit = pulls.get(text(&run, "head_sha"));
            let of_tag = releases.of_run(&run, log);
            let mut objects = Links::from([(object.clone(), None)]);
            // Two releases can have one commit. Then the tag says which of them the run is for
            let is_other = |object: &&String| {
                of_tag.is_some()
                    && (releases.by_tag.values()).any(|(_, release)| release == *object)
            };
            let of_commit = of_commit.into_iter().flatten();
            link_all(&mut objects, of_commit.filter(|(o, _)| !is_other(o)));
            if let Some(release) = of_tag {
                link(&mut objects, release, None);
            }
            let last = run["run_attempt"].as_u64().unwrap_or(1);
            for number in 1..last {
                let attempt = self.attempt_of(&object, number)?;
                self.attempt(&activity, &run, (number, &attempt), &objects, log);
            }
            let attempt = self.last_attempt(&object, &run, last)?;
            self.attempt(&activity, &run, (last, &attempt), &objects, log);
        }
        Ok(())
    }

    /// The last attempt of a run: the run as the list gives it, if its time can be believed.
    fn last_attempt(&self, object: &str, run: &Value, number: u64) -> Result<Value, GitHubError> {
        if !is_changed_late(run) {
            return Ok(run.clone());
        }
        let mut attempt = self.attempt_of(object, number)?;
        if attempt.is_null() {
            // It ran, but nothing says when it ended
            attempt.clone_from(run);
            attempt["updated_at"] = Value::Null;
        }
        Ok(attempt)
    }

    /// What GitHub says about one attempt of a run, or nothing if it no longer has it.
    fn attempt_of(&self, run: &str, number: u64) -> Result<Value, GitHubError> {
        match self.github.get(&format!("repos/{run}/attempts/{number}")) {
            Err(GitHubError::NotFound { .. }) => Ok(Value::Null),
            answer => Ok(answer?.body),
        }
    }

    /// One attempt of a run: the first one, or a later one if a person or program ran it again.
    fn attempt(
        &self,
        activity: &str,
        run: &Value,
        (number, attempt): (u64, &Value),
        objects: &Links,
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

/// Goes from these commits to those before them, up to `known` ones, and adds them to `new`. What
/// comes back are the commits whose parents are not there yet.
fn follow(
    mut next: Vec<String>,
    parents: &BTreeMap<String, Vec<String>>,
    known: &BTreeMap<String, String>,
    new: &mut BTreeSet<String>,
) -> Vec<String> {
    let mut awaited = Vec::new();
    while let Some(one) = next.pop() {
        if known.contains_key(&one) || new.contains(&one) {
            continue;
        }
        if let Some(before) = parents.get(&one) {
            next.extend(before.iter().cloned());
            new.insert(one);
        } else {
            awaited.push(one);
        }
    }
    awaited
}

/// Whether a run that ended was last changed so long after its start that the change may not be its
/// end. GitHub sometimes changes old runs. The attempt itself then still has the right time.
fn is_changed_late(run: &Value) -> bool {
    let times = time(&run["run_started_at"]).zip(time(&run["updated_at"]));
    text(run, "status") == "completed"
        && times.is_some_and(|(start, change)| change.duration_since(start) > BELIEVED)
}

/// Whether GitHub no longer has the account with this id. It gives none, or the account `ghost`.
fn is_gone(id: &Value) -> bool {
    id.is_null() || id.as_u64() == Some(10137)
}

/// Whether a person or a program did it. The name stays out of the log.
fn kind_of(user: &Value) -> String {
    match text(user, "type") {
        _ if is_gone(&user["id"]) => "unknown",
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
