//! Reads what a step itself says about who does it and what it gives.

use std::collections::{HashMap, HashSet};

use roxmltree::Node;
use serde_json::{Map, Value, json};

use super::{
    Draft, MIF, Reader, address, children, is_bpmn, is_own, named, plain, stated, text_of,
};
use crate::exchange::import::ImportError;

const ROLES: [&str; 4] = [
    "performer",
    "humanPerformer",
    "potentialOwner",
    "resourceRole",
];
const TWICE: &str = "A step gives several results with the same name. They stand as one";
const SAME: &str =
    "A performer has the name of a lane or of another performer, so it is taken for the same one";
/// The types of record that can do something.
pub(in crate::exchange) const PEOPLE: [&str; 4] =
    ["role", "organization-unit", "component", "technology"];

/// Whether the sets of a specification say more than that everything in it is there.
fn has_choice(inner: Node<'_, '_>) -> bool {
    ["inputSet", "outputSet"].into_iter().any(|kind| {
        let mut parts = named(inner, kind).flat_map(children);
        named(inner, kind).count() > 1
            || named(inner, kind).any(|set| stated(set, "name").is_some())
            || parts
                .any(|part| !matches!(part.tag_name().name(), "dataInputRefs" | "dataOutputRefs"))
    })
}

/// Whether the element names somebody who does the step around it.
pub(super) fn is_performer(node: Node<'_, '_>) -> bool {
    let name = node.tag_name().name();
    ROLES.contains(&name) && name != "resourceRole"
}

/// The type of record for a lane or a resource: a role, if the file does not say that it is
/// something else.
fn who(node: Node<'_, '_>) -> &'static str {
    let given = node.attribute((MIF, "type"));
    let known = PEOPLE.into_iter().find(|kind| Some(*kind) == given);
    known.unwrap_or("role")
}

impl<'a, 'i> Reader<'a, 'i> {
    /// Links an activity to those whom it names itself.
    pub(super) fn add_performers(
        &mut self,
        node: Node<'a, 'i>,
        place: usize,
    ) -> Result<(), ImportError> {
        for role in children(node).filter(|one| ROLES.contains(&one.tag_name().name())) {
            self.add_performer(role, node, place)?;
        }
        Ok(())
    }

    fn add_performer(
        &mut self,
        role: Node<'a, 'i>,
        node: Node<'a, 'i>,
        place: usize,
    ) -> Result<(), ImportError> {
        let kind = role.tag_name().name();
        let refers = named(role, "resourceRef").next();
        let by = refers.and_then(|by| {
            let id = text_of(by);
            self.nodes.get(self.target(id.trim())).copied()
        });
        let by = match by {
            Some(by) if kind != "resourceRole" => self.performer(node, by)?,
            _ => None,
        };
        if let (Some(by), Some(refers)) = (by, refers) {
            self.seen.extend([role.id(), refers.id()]);
            self.link(place, "activity-performed-by", by);
            if kind == "potentialOwner" {
                let what = "It names who may do it, as a `potentialOwner`. The records say that they do it";
                self.otherwise(what, node);
            }
            return Ok(());
        }
        let parts = role.descendants().filter(|one| is_bpmn(*one));
        self.seen.extend(parts.map(|one| one.id()));
        let what = if kind == "resourceRole" {
            "Somebody with another part in the work, as a `resourceRole`. The file does not say which"
        } else {
            "A performer that is no `resource` and no lane of the file, but for example an expression"
        };
        self.leave(what, node);
        Ok(())
    }

    /// Makes a draft of a lane or a resource.
    pub(super) fn add_person(&mut self, node: Node<'a, 'i>) -> Result<usize, ImportError> {
        let place = self.add_draft(node, who(node))?;
        self.set_name(node, place, None);
        self.add_texts(node, place);
        let name = self.found.drafts.get(place).map_or("", Draft::name);
        self.people.entry(name.to_owned()).or_default().push(place);
        self.records
            .extend(address(node, "record").map(|record| (place, record)));
        Ok(place)
    }

    /// Notes that a resource is somebody who has a draft already.
    fn note_same(&mut self, by: Node<'a, 'i>, place: usize) {
        self.seen.insert(by.id());
        let known = self.found.drafts.get(place).map(Draft::name);
        if !is_own(by) {
            self.otherwise(SAME, by);
        } else if known != stated(by, "name") {
            let what = "A performer has another name than the lane of the same record. That of the lane counts";
            self.otherwise(what, by);
        }
    }

    /// The place of the draft for a resource or a lane.
    fn performer(
        &mut self,
        step: Node<'a, 'i>,
        by: Node<'a, 'i>,
    ) -> Result<Option<usize>, ImportError> {
        let name = by.tag_name().name();
        // The lane around the step comes first, as other pools can have one with the same name
        let lane = step.ancestors().find_map(|one| self.lanes.get(&one.id()));
        let lane = lane.copied().filter(|lane| {
            let same = if is_own(by) {
                self.records.get(lane).copied() == address(by, "record")
            } else {
                self.found.drafts.get(*lane).map(Draft::name) == stated(by, "name")
            };
            name == "resource" && same
        });
        if let Some(lane) = lane {
            self.note_same(by, lane);
            return Ok(Some(lane));
        }
        let known = self.of.get(&by.id()).copied();
        if known.is_some() || name != "resource" {
            return Ok(known.filter(|_| matches!(name, "resource" | "lane")));
        }
        let same = if is_own(by) {
            let same = address(by, "record").and_then(|record| self.urns.get(record));
            let drafts = &self.found.drafts;
            let is_person = |place: &usize| {
                drafts
                    .get(*place)
                    .is_some_and(|one| PEOPLE.contains(&one.kind))
            };
            same.copied().filter(is_person)
        } else {
            // If several have the name, nothing says which one is meant
            let all = stated(by, "name").and_then(|name| self.people.get(name));
            match all.map(Vec::as_slice) {
                Some([one]) => Some(*one),
                _ => None,
            }
        };
        if let Some(same) = same {
            self.of.insert(by.id(), same);
            self.note_same(by, same);
            return Ok(Some(same));
        }
        let place = self.add_person(by)?;
        self.found.performers += 1;
        Ok(Some(place))
    }

    /// Links a step without a lane to the lane of the subprocess around it. If the step, or a
    /// subprocess that is nearer than that lane, names its own performer, the lane does not count.
    pub(super) fn inherit_lane(&mut self, node: Node<'a, 'i>, place: usize) {
        let lane = |one: &Node<'_, '_>| self.lanes.get(&one.id());
        let mut around = node.ancestors();
        let nearest = around.find(|one| lane(one).is_some() || self.performed.contains(&one.id()));
        let lane = nearest.as_ref().and_then(lane);
        let Some((lane, by)) = lane.and_then(|lane| Some((*lane, self.found.drafts.get(*lane)?)))
        else {
            return;
        };
        let link = match self.draft(node).map_or("", |draft| draft.kind) {
            "process-activity" => "activity-performed-by",
            "decision-point" if by.kind == "role" => "decided-by",
            _ => return,
        };
        self.link(place, link, lane);
        let what = "It has no lane, but the subprocess around it has one, so that one counts";
        self.otherwise(what, node);
    }

    /// Reads what an activity gives: its data outputs, and the data objects that it writes.
    pub(super) fn add_results(&mut self, node: Node<'a, 'i>, place: usize) {
        let inner: Vec<_> = named(node, "ioSpecification").collect();
        let outputs: Vec<_> = inner
            .iter()
            .flat_map(|one| named(*one, "dataOutput"))
            .collect();
        self.seen.extend(inner.iter().map(Node::id));
        if inner.iter().any(|one| has_choice(*one)) {
            let what = "Which results belong together, or are not always given";
            self.leave(what, node);
        }
        let mut results = Vec::new();
        let mut known = HashSet::new();
        // Each output, with the names of the data objects that it goes to
        let mut goals: Vec<Vec<String>> = outputs.iter().map(|_| Vec::new()).collect();
        let mut others = Vec::new();
        let places = outputs.iter().enumerate();
        let places: HashMap<_, _> = places.map(|(of, one)| (one.id(), of)).collect();
        for way in named(node, "dataOutputAssociation") {
            self.seen.insert(way.id());
            let ends = children(way);
            let ends =
                ends.filter(|one| matches!(one.tag_name().name(), "sourceRef" | "targetRef"));
            self.seen.extend(ends.map(|one| one.id()));
            let target = named(way, "targetRef").next().map(text_of);
            let object = target.and_then(|target| self.object(target.trim()));
            let of = named(way, "sourceRef").find_map(|one| {
                let source = self.nodes.get(self.target(text_of(one).trim()))?;
                places.get(&source.id()).copied()
            });
            match of.and_then(|of| goals.get_mut(of)) {
                Some(goals) => goals.extend(object),
                None => others.push(object),
            }
        }
        for (output, goals) in outputs.into_iter().zip(goals) {
            self.seen.insert(output.id());
            let own = stated(output, "name");
            if own.is_some_and(|own| goals.iter().any(|goal| goal != own)) {
                let what = "A result has one name in the step and another as a data object. That of the data object counts";
                self.otherwise(what, node);
            }
            let is_named_here = goals.is_empty();
            let mut labels: Vec<String> = if is_named_here {
                own.map(str::to_owned).into_iter().collect()
            } else {
                goals
            };
            if labels.is_empty() {
                others.push(None);
            }
            // Our own file can state two results of the same name, but a data object is one result
            let given = labels.len();
            labels.retain(|label| known.insert(label.clone()) || (is_named_here && is_own(node)));
            if labels.len() < given {
                self.otherwise(TWICE, node);
            }
            // The texts belong to the output, so only its first result has them
            let mut says = if labels.is_empty() {
                Map::new()
            } else {
                self.result_texts(node, output)
            };
            for label in labels {
                let mut result = std::mem::take(&mut says);
                result.insert("label".to_owned(), json!(label));
                results.push(Value::Object(result));
            }
        }
        for label in others {
            let Some(label) = label else {
                let what =
                    "A result that has no name, for example because it only goes to a data store";
                self.leave(what, node);
                continue;
            };
            if known.insert(label.clone()) {
                results.push(json!({"label": label}));
            } else {
                self.otherwise(TWICE, node);
            }
        }
        self.found.results += results.len();
        if let Some(draft) = self.found.drafts.get_mut(place) {
            for result in results {
                draft.add("work_outputs", result);
            }
        }
    }

    /// What our own files say about a result. The `id` of each text says what it is.
    fn result_texts(&mut self, node: Node<'a, 'i>, output: Node<'a, 'i>) -> Map<String, Value> {
        let mut says = Map::new();
        let mut values = Vec::new();
        for part in named(output, "documentation").filter(|_| is_own(node)) {
            let what = plain(part, "id").zip(plain(output, "id"));
            let what = what.and_then(|(id, of)| id.strip_prefix(of)?.strip_prefix('_'));
            match what {
                Some("done_when") => {
                    says.insert("done_when".to_owned(), json!(text_of(part)));
                },
                Some(what) if what.starts_with("value_") => values.push(text_of(part)),
                _ => continue,
            }
            self.seen.insert(part.id());
        }
        if !values.is_empty() {
            says.insert("allowed_values".to_owned(), json!(values));
        }
        says
    }

    /// The name of a data object. It can stand at the object, or at a reference to it.
    fn object(&mut self, id: &str) -> Option<String> {
        let node = self.nodes.get(self.target(id)).copied()?;
        let inner = match node.tag_name().name() {
            "dataObject" => None,
            "dataObjectReference" => plain(node, "dataObjectRef"),
            _ => return None,
        };
        let inner = inner.and_then(|id| self.nodes.get(self.target(id)).copied());
        let inner = inner.filter(|one| one.tag_name().name() == "dataObject");
        let other = inner.and_then(|inner| stated(inner, "name"));
        let name = stated(node, "name").or(other)?;
        self.seen.insert(node.id());
        // Another name of the object would be lost, so then the object is named as not read
        let inner = inner.filter(|_| other.is_none_or(|other| other == name));
        self.seen.extend(inner.map(|inner| inner.id()));
        Some(name.to_owned())
    }
}
