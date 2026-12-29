//! The flow of one process: its steps and the links between them.

use std::collections::{BTreeMap, BTreeSet};

/// How a gateway treats its branches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Gateway {
    /// One branch only. An event-based gateway is one too.
    Exclusive,
    /// Every branch.
    Parallel,
    /// One branch or more.
    Inclusive,
}

/// What a step of the flow does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Step {
    /// The process starts here.
    Start,
    /// The process, or one branch of it, ends here.
    End,
    /// Work, or an event on the way. Everything that follows it starts.
    Work,
    /// The flow divides.
    Split(Gateway),
    /// Branches come together.
    Join(Gateway),
}

/// The steps of a process by name, and which one follows which.
#[derive(Debug, Default)]
pub struct Flow {
    pub(crate) steps: BTreeMap<String, Step>,
    pub(crate) links: BTreeSet<(String, String)>,
    pub(crate) departures: BTreeSet<(String, String)>,
}

impl Flow {
    /// Adds a step.
    pub fn step(&mut self, name: &str, step: Step) {
        self.steps.insert(name.to_owned(), step);
    }

    /// Says that `to` follows `from`. Both must be steps by the time of the check;
    /// a link of an unknown step is left out.
    pub fn link(&mut self, from: &str, to: &str) {
        self.links.insert((from.to_owned(), to.to_owned()));
    }

    /// Says that an exception at `from` is handled by `to`, instead of what follows `from`.
    pub fn depart(&mut self, from: &str, to: &str) {
        self.departures.insert((from.to_owned(), to.to_owned()));
    }
}
