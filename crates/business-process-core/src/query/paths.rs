//! What comes next, and all paths between two steps.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

use serde_json::{Value, json};

use super::map::{Map, Place};
use super::ways::{Spot, Way, join, spots, ways};

/// The ways from a step, and on from there, for as many steps as asked. Each step is told once.
pub(super) fn next(map: &Map<'_>, first: Vec<Way>, start: Place, steps: usize) -> Vec<Value> {
    let mut found = Vec::new();
    let mut seen = vec![Spot::at(start)];
    let mut here = first;
    for step in 1..=steps {
        if here.is_empty() {
            break;
        }
        let mut then = Vec::new();
        for way in here {
            let mut told = json!({"step": step});
            join(&mut told, way.told);
            found.push(told);
            // What lies behind a subprocess is told when the way comes out of it
            if let Some(to) = way.to.filter(|_| !way.is_over)
                && !seen.iter().any(|one| one.is_same(&to))
            {
                seen.push(to.clone());
                then.push(to);
            }
        }
        here = then.iter().flat_map(|spot| ways(map, spot)).collect();
    }
    found
}

/// A path that is not finished: how long it will be at least, which way it took at each step, and
/// where it has been.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Started {
    length: usize,
    turns: Vec<usize>,
    spots: Vec<Spot>,
}

/// The ways of each spot, looked up once.
struct Walk<'a, 'b> {
    map: &'b Map<'a>,
    known: BTreeMap<Spot, Vec<(Spot, Value)>>,
    goal: Place,
}

impl Walk<'_, '_> {
    fn ways(&mut self, spot: &Spot) -> &[(Spot, Value)] {
        let map = self.map;
        self.known.entry(spot.clone()).or_insert_with(|| {
            let ways = ways(map, spot).into_iter().filter(|way| !way.is_over);
            ways.filter_map(|way| Some((way.to?, way.told))).collect()
        })
    }

    /// How many steps it takes from a spot to the goal without a spot of `taken`.
    fn distance(&mut self, from: &Spot, taken: &[Spot]) -> Option<usize> {
        let goal = self.goal;
        let mut seen: BTreeSet<Spot> = taken.iter().cloned().collect();
        let mut todo = VecDeque::from([(from.clone(), 0)]);
        while let Some((spot, steps)) = todo.pop_front() {
            if spot.step == goal {
                return Some(steps);
            }
            if seen.insert(spot.clone()) {
                let next = self.ways(&spot).iter();
                todo.extend(next.map(|(to, _)| (to.clone(), steps + 1)));
            }
        }
        None
    }

    fn told(&mut self, turns: &[usize], spots: &[Spot]) -> Value {
        let steps: Vec<&str> = spots.iter().map(|spot| self.map.label(spot.step)).collect();
        let ways = turns.iter().zip(spots).filter_map(|(turn, spot)| {
            let way = self.ways(spot).get(*turn);
            way.map(|(_, told)| told.clone())
        });
        let ways: Vec<Value> = ways.collect();
        json!({"steps": steps, "ways": ways})
    }
}

/// The paths from one step to another, the shortest first, and whether there are more than `limit`.
/// No path goes through one step twice, but it may end where it began.
pub(super) fn paths(map: &Map<'_>, from: Place, to: Place, limit: usize) -> (Vec<Value>, bool) {
    let mut walk = Walk {
        map,
        known: BTreeMap::new(),
        goal: to,
    };
    let mut found = Vec::new();
    let start = |spot| {
        Reverse(Started {
            length: 0,
            turns: Vec::new(),
            spots: vec![spot],
        })
    };
    // Inside a subprocess, the way on depends on the activity that led there
    let mut started: BinaryHeap<_> = spots(map, from).into_iter().map(start).collect();
    while let Some(Reverse(Started { turns, spots, .. })) = started.pop() {
        let Some(here) = spots.last() else { continue };
        if here.step == to && !turns.is_empty() {
            let told = walk.told(&turns, &spots);
            if found.contains(&told) {
                continue;
            }
            if found.len() == limit {
                return (found, true);
            }
            found.push(told);
            continue;
        }
        let next = walk.ways(here).to_vec();
        for (turn, (spot, _)) in next.into_iter().enumerate() {
            // Only a path that can still be finished is followed, so none is tried in vain
            let is_back = spot.step == to;
            let left = if is_back {
                Some(0)
            } else {
                walk.distance(&spot, &spots)
            };
            if let Some(left) = left {
                let (mut turns, mut spots) = (turns.clone(), spots.clone());
                turns.push(turn);
                spots.push(spot);
                started.push(Reverse(Started {
                    length: turns.len() + left,
                    turns,
                    spots,
                }));
            }
        }
    }
    (found, false)
}
