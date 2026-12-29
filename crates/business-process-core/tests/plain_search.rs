//! Holds the check of splits to a plain search that takes no shortcuts.
//!
//! The check leaves out steps and exceptions that change nothing, so that large processes
//! stay small enough. This test makes many small processes and asks both for a verdict.

use std::collections::{BTreeSet, VecDeque};

use business_process_core::{Flow, Gateway, Step};

/// A link as from, to, and whether it is an exception.
type Link = (usize, usize, bool);

#[derive(Debug)]
struct Process {
    steps: Vec<Step>,
    links: Vec<Link>,
}

impl Process {
    fn ways(&self, step: usize, departs: bool) -> Vec<usize> {
        let all = 0..self.links.len();
        all.filter(|&l| self.links[l].0 == step && self.links[l].2 == departs)
            .collect()
    }

    /// The steps that lead to one of `goals` without passing `avoid`.
    fn before(&self, goals: &[usize], avoid: Option<usize>) -> BTreeSet<usize> {
        let mut found: BTreeSet<usize> = goals
            .iter()
            .copied()
            .filter(|&g| Some(g) != avoid)
            .collect();
        for _ in &self.steps {
            let more = self
                .links
                .iter()
                .filter(|l| found.contains(&l.1))
                .map(|l| l.0);
            let more: Vec<usize> = more.filter(|&s| Some(s) != avoid).collect();
            found.extend(more);
        }
        found
    }

    /// The tokens that `step` takes to start, or `None` while it waits.
    fn taken(&self, step: usize, token: usize, state: &BTreeSet<usize>) -> Option<Vec<usize>> {
        let into = (0..self.links.len()).filter(|&l| self.links[l].1 == step);
        let (here, missing): (Vec<usize>, Vec<usize>) = into.partition(|l| state.contains(l));
        match self.steps[step] {
            Step::Join(Gateway::Parallel) => missing.is_empty().then_some(here),
            Step::Join(Gateway::Inclusive) => {
                let sources: Vec<usize> = missing.iter().map(|&l| self.links[l].0).collect();
                let coming = self.before(&sources, Some(step));
                let waits = state.iter().any(|&l| coming.contains(&self.links[l].1));
                (!waits).then_some(here)
            },
            _ => Some(vec![token]),
        }
    }

    fn choices(&self, step: usize) -> Vec<Vec<usize>> {
        let next = self.ways(step, false);
        let one_each = |links: Vec<usize>| links.into_iter().map(|l| vec![l]);
        let mut all: Vec<Vec<usize>> = match self.steps[step] {
            Step::Split(Gateway::Exclusive) if !next.is_empty() => one_each(next).collect(),
            Step::Split(Gateway::Inclusive) if !next.is_empty() => (1..1_usize << next.len())
                .map(|set| {
                    (0..next.len())
                        .filter(|i| set >> i & 1 == 1)
                        .map(|i| next[i])
                        .collect()
                })
                .collect(),
            _ => vec![next],
        };
        all.extend(one_each(self.ways(step, true)));
        all
    }

    /// Whether every split closes.
    fn closes(&self) -> bool {
        let every = 0..self.steps.len();
        let last: Vec<usize> = every.filter(|&s| self.ways(s, false).is_empty()).collect();
        if self.before(&last, None).len() < self.steps.len() {
            return false;
        }
        let first = self.choices(0).into_iter().map(|c| c.into_iter().collect());
        let mut todo: VecDeque<BTreeSet<usize>> = first.collect();
        let mut seen: BTreeSet<BTreeSet<usize>> = BTreeSet::new();
        while let Some(state) = todo.pop_front() {
            if !seen.insert(state.clone()) {
                continue;
            }
            let Some(after) = self.after(&state) else {
                return false;
            };
            if after.is_empty() && !state.is_empty() {
                return false;
            }
            todo.extend(after);
        }
        true
    }

    /// The states after `state`, or `None` where a link would hold two tokens.
    fn after(&self, state: &BTreeSet<usize>) -> Option<Vec<BTreeSet<usize>>> {
        let mut found = Vec::new();
        for &token in state {
            let step = self.links[token].1;
            let taken = self.taken(step, token, state);
            let given = if taken.is_some() {
                self.choices(step)
            } else {
                Vec::new()
            };
            for links in given {
                found.push(moved(state, taken.as_deref().unwrap_or_default(), links)?);
            }
        }
        Some(found)
    }

    fn flow(&self) -> Flow {
        let mut flow = Flow::default();
        for (i, step) in self.steps.iter().enumerate() {
            flow.step(&format!("n{i}"), *step);
        }
        for (from, to, departs) in &self.links {
            let (from, to) = (format!("n{from}"), format!("n{to}"));
            if *departs {
                flow.depart(&from, &to);
            } else {
                flow.link(&from, &to);
            }
        }
        flow
    }
}

/// The state after one step, or `None` where a link would hold two tokens.
fn moved(state: &BTreeSet<usize>, taken: &[usize], given: Vec<usize>) -> Option<BTreeSet<usize>> {
    let mut next: BTreeSet<usize> = state
        .iter()
        .copied()
        .filter(|l| !taken.contains(l))
        .collect();
    given.into_iter().all(|l| next.insert(l)).then_some(next)
}

/// The same numbers in every run.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).map_or(0, |n| n % limit)
    }
}

/// A process of a few steps. Step 0 is the start and the last step is the end.
fn process(numbers: &mut Numbers) -> Process {
    let count = 4 + numbers.below(5);
    let gateways = [Gateway::Exclusive, Gateway::Parallel, Gateway::Inclusive];
    let mut steps = vec![Step::Start];
    for _ in 2..count {
        let gateway = gateways[numbers.below(3)];
        steps.push(match numbers.below(5) {
            0 => Step::Split(gateway),
            1 => Step::Join(gateway),
            _ => Step::Work,
        });
    }
    steps.push(Step::End);
    let mut links: BTreeSet<Link> = BTreeSet::new();
    for (from, step) in steps.iter().enumerate().take(count - 1) {
        let ways = if matches!(step, Step::Split(_)) { 2 } else { 1 };
        for _ in 0..ways {
            // Mostly forward, and now and then back.
            let back = from > 1 && numbers.below(8) == 0;
            let to = if back {
                1 + numbers.below(from)
            } else {
                from + 1 + numbers.below(count - from - 1)
            };
            links.insert((from, to, false));
        }
        if numbers.below(3) == 0 {
            links.insert((from, 1 + numbers.below(count - 1), true));
        }
    }
    Process {
        steps,
        links: links.into_iter().collect(),
    }
}

#[cfg(test)]
mod plain_search {
    use super::{Numbers, process};
    use business_process_core::check_splits;

    #[test]
    fn the_check_and_a_plain_search_agree() {
        let mut numbers = Numbers(7);
        let mut closed = 0;
        for _ in 0..5_000 {
            let process = process(&mut numbers);
            let found = check_splits(&process.flow());
            assert_eq!(
                found.is_empty(),
                process.closes(),
                "{found:?} for {process:?}"
            );
            closed += usize::from(found.is_empty());
        }
        assert!(
            (500..4_500).contains(&closed),
            "{closed} of 5000 close, so one side is hardly tested"
        );
    }
}
