//! The steps of a process with those of its subprocesses, and who does them.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::map::{Map, Place};
use super::ways::{after, ends, starts};

/// One step of a process, or of a subprocess in it.
pub(super) struct Row {
    pub(super) step: Place,
    pub(super) process: Place,
    /// The activities whose subprocess the step is in, the outermost first.
    pub(super) within: Vec<Place>,
}

impl Row {
    pub(super) fn told(&self, map: &Map<'_>) -> Value {
        let mut told = json!({
            "element": map.label(self.step),
            "process": map.label(self.process),
            "depth": self.within.len(),
        });
        let by = map.performers(self.step);
        if !by.is_empty() {
            told["by"] = json!(map.labels(&by));
        }
        if let Some(activity) = self.within.last() {
            told["within"] = json!(map.label(*activity));
        }
        told
    }
}

/// All steps in their order. Those of a subprocess stand behind the activity that it belongs to.
pub(super) fn rows(map: &Map<'_>, process: Place) -> Vec<Row> {
    let mut found = Vec::new();
    let mut todo = below(map, process, &[]);
    while let Some(row) = todo.pop() {
        let mut within = row.within.clone();
        within.push(row.step);
        // A process that the work is in already is not told again inside itself
        let is_in = |process: &Place| {
            let mut around = within.iter();
            around.any(|one| map.from(*one, "has-element").contains(process))
        };
        let inside = map.to(row.step, "decomposed-as").into_iter().rev();
        for process in inside.filter(|process| !is_in(process)) {
            todo.extend(below(map, process, &within));
        }
        found.push(row);
    }
    found
}

/// The steps of one process, the last one first.
fn below(map: &Map<'_>, process: Place, within: &[Place]) -> Vec<Row> {
    let rows = in_order(map, process).into_iter().rev().map(|step| Row {
        step,
        process,
        within: within.to_vec(),
    });
    rows.collect()
}

/// The steps of a process, each after those that lead to it, except where the flow goes back. Of two
/// outcomes, the way of the first one is told first.
pub(super) fn in_order(map: &Map<'_>, process: Place) -> Vec<Place> {
    let mut steps = map.steps(process);
    steps.sort_by_key(|step| {
        let shown = map.record(*step);
        let shown = shown.and_then(|one| one.entity()["display_order"].as_i64());
        (shown.unwrap_or(i64::MAX), map.label(*step))
    });
    let mut first = starts(map, &steps);
    first.extend(steps.iter().copied());
    let mut seen = BTreeSet::new();
    let mut parts = Vec::new();
    for start in first {
        // One start after the other. What it alone leads to stands behind it
        let mut part = Vec::new();
        let mut todo = vec![(start, false)];
        while let Some((step, is_done)) = todo.pop() {
            if is_done {
                part.push(step);
            } else if seen.insert(step) {
                todo.push((step, true));
                let next = after(map, step, &steps).into_iter();
                todo.extend(next.map(|to| (to, false)));
            }
        }
        part.reverse();
        parts.push(part);
    }
    parts.concat()
}

/// The activities with a subprocess, at every level.
pub(super) fn nested(map: &Map<'_>, rows: &[Row]) -> Vec<Value> {
    let mut found = Vec::new();
    for row in rows {
        for process in map.to(row.step, "decomposed-as") {
            let (starts, last) = ends(map, process);
            found.push(json!({
                "activity": map.label(row.step),
                "process": map.label(row.process),
                "depth": row.within.len() + 1,
                "subprocess": map.label(process),
                "starts": map.labels(&starts),
                "ends": map.labels(&last),
                "steps": map.labels(&in_order(map, process)),
            }));
        }
    }
    found
}

/// The activities that are said to be a subprocess, but that no record describes.
pub(super) fn undescribed(map: &Map<'_>, rows: &[Row]) -> Vec<Place> {
    let mut seen = BTreeSet::new();
    let steps = rows.iter().map(|row| row.step);
    let open = steps.filter(|step| {
        let kind = map.record(*step).map(|one| one.text("activity_type"));
        kind == Some("subprocess")
            && map.to(*step, "decomposed-as").is_empty()
            && seen.insert(*step)
    });
    open.collect()
}
