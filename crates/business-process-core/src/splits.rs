//! Whether every split closes: each branch reaches a join or an end.
//!
//! The check plays the process with tokens, as BPMN describes it. A token on a link says
//! that the step at its end may start. From each start, it follows every state that the
//! tokens can reach, and reports three faults:
//!
//! - two tokens on one link: branches met without a join, so a step runs twice;
//! - tokens that cannot move: a join waits for a branch that never comes;
//! - steps that no longer have a way to an end.
//!
//! An exception takes the work out of the normal flow, so it is one more choice at its step.
//!
//! What changes nothing is taken out first: work with one link in, one link out and no
//! exception, and an exception that leads back to its own step or to where the work goes
//! anyway. An exception that leads to a join that waits stays, because the join counts it.
//! `tests/plain_search.rs` holds the result to a search without these shortcuts.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

use crate::{Flow, Gateway, Step};

/// More states than this are not followed. The process is then reported, never passed.
const MOST_STATES: usize = 20_000;
/// An inclusive split with more branches than this has too many combinations.
const MOST_INCLUSIVE_BRANCHES: usize = 12;

/// The links that hold a token, as sorted positions in [`Net::links`].
type State = BTreeSet<usize>;

#[derive(Debug, Clone)]
struct Link<'a> {
    from: &'a str,
    to: &'a str,
    /// The last step before `to` in the process as written.
    last: &'a str,
    /// Whether an exception leads this way, instead of all the other links.
    departs: bool,
}

struct Net<'a> {
    steps: BTreeMap<&'a str, Step>,
    links: Vec<Link<'a>>,
}

/// What can happen next in one state.
struct Move<'a> {
    taken: Vec<usize>,
    given: Vec<usize>,
    /// The split that started several branches.
    split: Option<&'a str>,
}

/// Every split of `flow` that does not close, one line for each fault, in a fixed order.
pub fn check_splits(flow: &Flow) -> Vec<String> {
    let net = Net::new(flow);
    let mut found = net.without_an_end();
    found.extend(net.play());
    found
}

impl<'a> Net<'a> {
    fn new(flow: &'a Flow) -> Self {
        let steps: BTreeMap<&str, Step> =
            flow.steps.iter().map(|(n, s)| (n.as_str(), *s)).collect();
        let normal = flow.links.iter().map(|l| (l, false));
        let links = normal
            .chain(flow.departures.iter().map(|l| (l, true)))
            .map(|((from, to), departs)| Link {
                from,
                to,
                last: from,
                departs,
            })
            .filter(|l| steps.contains_key(l.from) && steps.contains_key(l.to))
            .collect();
        Self { steps, links }
    }

    fn out_of(&self, step: &str) -> Vec<usize> {
        self.positions(|l| l.from == step && !l.departs)
    }

    fn departures(&self, step: &str) -> Vec<usize> {
        self.positions(|l| l.from == step && l.departs)
    }

    fn links_to(&self, step: &str) -> Vec<usize> {
        self.positions(|l| l.to == step)
    }

    fn positions(&self, wanted: impl Fn(&Link<'a>) -> bool) -> Vec<usize> {
        let all = self.links.iter().enumerate();
        all.filter(|(_, l)| wanted(l)).map(|(i, _)| i).collect()
    }

    /// The steps from which one of `goals` can be reached without passing `avoid`.
    fn leading_to(&self, goals: &[&'a str], avoid: Option<&str>) -> BTreeSet<&'a str> {
        let mut found: BTreeSet<&str> = BTreeSet::new();
        let mut todo = goals.to_vec();
        while let Some(step) = todo.pop() {
            if Some(step) != avoid && found.insert(step) {
                todo.extend(self.links.iter().filter(|l| l.to == step).map(|l| l.from));
            }
        }
        found
    }

    /// Steps in a loop with no way out. An exception can be the way out. A step that leads nowhere is another rule's fault.
    fn without_an_end(&self) -> Vec<String> {
        let names = || self.steps.keys().copied();
        let last: Vec<&str> = names().filter(|s| self.out_of(s).is_empty()).collect();
        let fine = self.leading_to(&last, None);
        let stuck: Vec<&str> = names().filter(|s| !fine.contains(s)).collect();
        if stuck.is_empty() {
            return Vec::new();
        }
        vec![format!("no way leads to an end from {}", stuck.join(", "))]
    }

    /// Takes out what changes nothing, so that fewer states are left to follow.
    fn shorten(mut self) -> Self {
        while self.take_out_departure() || self.take_out_work() {}
        self
    }

    /// Takes out an exception that leads back to its own step, or to where the work goes anyway.
    fn take_out_departure(&mut self) -> bool {
        let same = |l: &Link<'a>| match &*self.out_of(l.from) {
            [only] => self.links[*only].to == l.to,
            _ => false,
        };
        let changes_nothing =
            |l: &Link<'a>| l.departs && !self.waits(l.to) && (l.from == l.to || same(l));
        let idle = self.links.iter().position(changes_nothing);
        idle.is_some_and(|link| {
            self.links.remove(link);
            true
        })
    }

    /// Whether a step may need more than one token to start.
    fn waits(&self, step: &str) -> bool {
        matches!(self.steps[step], Step::Join(kind) if kind != Gateway::Exclusive)
    }

    /// Takes out a piece of work with one link in, one link out and no exception.
    fn take_out_work(&mut self) -> bool {
        let found = self.steps.iter().find_map(|(step, kind)| {
            let (before, after) = (self.links_to(step), self.out_of(step));
            let plain = *kind == Step::Work && self.departures(step).is_empty();
            match (&*before, &*after) {
                ([before], [after]) if plain && before != after => Some((*step, *before, *after)),
                _ => None,
            }
        });
        let Some((step, before, after)) = found else {
            return false;
        };
        self.links[before].to = self.links[after].to;
        self.links[before].last = self.links[after].last;
        self.links.remove(after);
        self.steps.remove(step);
        true
    }

    /// Follows every state. If there are too many, the last line says so.
    fn play(self) -> Vec<String> {
        let net = self.shorten();
        let mut twice: BTreeSet<(&str, String)> = BTreeSet::new();
        let mut faults: BTreeSet<String> = BTreeSet::new();
        let mut seen: HashSet<State> = HashSet::new();
        let starts = net.steps.iter().filter(|(_, s)| **s == Step::Start);
        let mut todo: VecDeque<(State, Vec<&str>)> = starts
            .flat_map(|(start, _)| {
                let first = net.out_of(start);
                let split = (first.len() > 1).then_some(*start);
                let away = net
                    .departures(start)
                    .into_iter()
                    .map(|one| (State::from([one]), Vec::new()));
                away.chain([(first.into_iter().collect(), split.into_iter().collect())])
            })
            .collect();
        let mut too_large = None;
        while let Some((state, splits)) = todo.pop_front() {
            let moves = match net.moves(&state) {
                Ok(moves) => moves,
                Err(split) => {
                    too_large = Some(format!(
                        "{split} has more than {MOST_INCLUSIVE_BRANCHES} branches, too many to check"
                    ));
                    break;
                },
            };
            if moves.is_empty() {
                faults.extend(net.waiting(&state));
            }
            for step in moves {
                let used = latest(&splits, step.split);
                match step.after(&state) {
                    Ok(after) if seen.insert(after.clone()) => todo.push_back((after, used)),
                    Ok(_) => (),
                    Err(link) => _ = twice.insert(net.clash(link, &used)),
                }
            }
            if seen.len() > MOST_STATES {
                too_large = Some(format!(
                    "has more than {MOST_STATES} states of parallel work, too many to check"
                ));
                break;
            }
        }
        faults.extend(net.meeting_places(twice));
        faults.into_iter().chain(too_large).collect()
    }

    /// The step that runs twice when `link` gets a second token, and what is said about it.
    fn clash(&self, link: usize, splits: &[&str]) -> (&'a str, String) {
        let place = self.links[link].from;
        (place, self.blame(place, splits))
    }

    /// The faults at steps where branches meet. The steps behind such a place run twice too,
    /// so they are named only if there is no such place.
    fn meeting_places(&self, mut twice: BTreeSet<(&'a str, String)>) -> Vec<String> {
        let meets = |place: &str| self.links_to(place).len() > 1;
        if twice.iter().any(|(place, _)| meets(place)) {
            twice.retain(|(place, _)| meets(place));
        }
        twice.into_iter().map(|(_, text)| text).collect()
    }

    /// Everything that can happen in `state`. The error is a split with too many branches.
    fn moves(&self, state: &State) -> Result<Vec<Move<'a>>, &'a str> {
        let mut moves = Vec::new();
        for &token in state {
            let name = self.links[token].to;
            let Some(taken) = self.taken(name, token, state) else {
                continue;
            };
            let away = self.departures(name).into_iter().map(|one| vec![one]);
            for given in self.given(name).ok_or(name)?.into_iter().chain(away) {
                moves.push(Move {
                    taken: taken.clone(),
                    split: (given.len() > 1).then_some(name),
                    given,
                });
            }
        }
        Ok(moves)
    }

    /// The choices of links that `step` can start. `None` if there are too many.
    fn given(&self, step: &str) -> Option<Vec<Vec<usize>>> {
        let next = self.out_of(step);
        match self.steps[step] {
            Step::Split(Gateway::Exclusive) if !next.is_empty() => {
                Some(next.into_iter().map(|one| vec![one]).collect())
            },
            Step::Split(Gateway::Inclusive) if !next.is_empty() => {
                (next.len() <= MOST_INCLUSIVE_BRANCHES).then(|| choices(&next))
            },
            _ => Some(vec![next]),
        }
    }

    /// The tokens that `step` takes when `token` reaches it, or `None` while it waits.
    fn taken(&self, step: &str, token: usize, state: &State) -> Option<Vec<usize>> {
        match self.steps[step] {
            Step::Join(kind @ (Gateway::Parallel | Gateway::Inclusive)) => {
                self.joined(step, kind, state)
            },
            _ => Some(vec![token]),
        }
    }

    /// The tokens that a join takes, or `None` while it waits.
    fn joined(&self, join: &str, kind: Gateway, state: &State) -> Option<Vec<usize>> {
        let (here, missing): (Vec<usize>, Vec<usize>) = self
            .links_to(join)
            .into_iter()
            .partition(|l| state.contains(l));
        let waits = if kind == Gateway::Parallel {
            !missing.is_empty()
        } else {
            // An inclusive join waits only for branches that can still arrive.
            let sources: Vec<&str> = missing.iter().map(|&l| self.links[l].from).collect();
            let before = self.leading_to(&sources, Some(join));
            state.iter().any(|&l| before.contains(self.links[l].to))
        };
        (!waits).then_some(here)
    }

    fn waiting(&self, state: &State) -> Vec<String> {
        let joins: BTreeSet<&str> = state.iter().map(|&l| self.links[l].to).collect();
        let line = |join: &&str| {
            let mut missing: Vec<&str> = (self.links_to(join).into_iter())
                .filter(|l| !state.contains(l))
                .map(|l| self.links[l].last)
                .collect();
            missing.sort_unstable();
            format!("{join} can wait for {} without end", missing.join(", "))
        };
        joins.iter().map(line).collect()
    }

    /// Says which split let `place` run twice: the last one with two branches that lead there.
    fn blame(&self, place: &'a str, splits: &[&str]) -> String {
        let meets = |split: &&&str| {
            let before = self.leading_to(&[place], Some(split));
            let branches = self.out_of(split);
            branches
                .iter()
                .filter(|&&l| before.contains(self.links[l].to))
                .count()
                > 1
        };
        if let Some(split) = splits.iter().rev().find(meets) {
            return format!("branches of {split} meet at {place} without a join");
        }
        let split = splits.last().copied().unwrap_or(place);
        format!("{split} can start again while one of its branches still runs")
    }
}

impl Move<'_> {
    /// The state after this move, or the link that would hold two tokens.
    fn after(&self, state: &State) -> Result<State, usize> {
        let mut next = state.clone();
        for link in &self.taken {
            next.remove(link);
        }
        for &link in &self.given {
            if !next.insert(link) {
                return Err(link);
            }
        }
        Ok(next)
    }
}

/// The splits in the order in which each was last used, with `used` as the last one.
fn latest<'a>(splits: &[&'a str], used: Option<&'a str>) -> Vec<&'a str> {
    let others = splits.iter().copied().filter(|s| Some(*s) != used);
    others.chain(used).collect()
}

/// Every choice of one link or more.
fn choices(links: &[usize]) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    for &link in links {
        let with: Vec<Vec<usize>> = all
            .iter()
            .map(|c| [c.as_slice(), &[link]].concat())
            .collect();
        all.extend(with);
    }
    all.retain(|c| !c.is_empty());
    all
}
