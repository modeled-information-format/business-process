//! Reads what a step itself says about who does it and what it gives.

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
/// The types of record that can do something.
pub(in crate::exchange) const PEOPLE: [&str; 4] =
    ["role", "organization-unit", "component", "technology"];

/// The type of record for a lane or a resource: a role, if the file does not say that it is
/// something else.
pub(super) fn who(node: Node<'_, '_>) -> &'static str {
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
            Some(by) if kind != "resourceRole" => self.performer(by)?,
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

    /// The place of the draft for a resource or a lane.
    fn performer(&mut self, by: Node<'a, 'i>) -> Result<Option<usize>, ImportError> {
        let name = by.tag_name().name();
        let known = self.of.get(&by.id()).copied();
        if known.is_some() || name != "resource" {
            return Ok(known.filter(|_| matches!(name, "resource" | "lane")));
        }
        let is_person = |one: &Draft| PEOPLE.contains(&one.kind);
        let drafts = &self.found.drafts;
        let same = if is_own(by) {
            let same = address(by, "record").and_then(|record| self.urns.get(record));
            let same = same.copied();
            same.filter(|same| drafts.get(*same).is_some_and(is_person))
        } else {
            let name = stated(by, "name");
            let mut all = drafts.iter();
            all.position(|one| is_person(one) && Some(one.name()) == name)
        };
        if let Some(same) = same {
            self.seen.insert(by.id());
            self.of.insert(by.id(), same);
            if !is_own(by) {
                let what = "A performer has the name of a lane or of another performer, so it is taken for the same one";
                self.otherwise(what, by);
            }
            return Ok(Some(same));
        }
        let place = self.add_draft(by, who(by))?;
        self.set_name(by, place, None);
        self.add_texts(by, place);
        self.found.performers += 1;
        Ok(Some(place))
    }

    /// Links a step without a lane to the lane of the subprocess around it.
    pub(super) fn inherit_lane(&mut self, node: Node<'a, 'i>, place: usize) {
        let lane = node.ancestors().find_map(|one| self.lanes.get(&one.id()));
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
        let mut results = Vec::new();
        // Each output, with the names of the data objects that it goes to
        let mut goals: Vec<Vec<String>> = outputs.iter().map(|_| Vec::new()).collect();
        let mut others = Vec::new();
        for way in named(node, "dataOutputAssociation") {
            self.seen.insert(way.id());
            let ends = children(way);
            let ends =
                ends.filter(|one| matches!(one.tag_name().name(), "sourceRef" | "targetRef"));
            self.seen.extend(ends.map(|one| one.id()));
            let target = named(way, "targetRef").next().map(text_of);
            let object = target.and_then(|target| self.object(target.trim()));
            let sources: Vec<_> = named(way, "sourceRef")
                .filter_map(|one| Some(self.nodes.get(self.target(text_of(one).trim()))?.id()))
                .collect();
            let of = outputs.iter().position(|one| sources.contains(&one.id()));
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
            let says = self.result_texts(node, output);
            let labels = if goals.is_empty() {
                own.map(str::to_owned).into_iter().collect()
            } else {
                goals
            };
            if labels.is_empty() {
                others.push(None);
            }
            results.extend(labels.into_iter().map(|label| {
                let mut result = Map::from_iter([("label".to_owned(), json!(label))]);
                result.extend(says.clone());
                Value::Object(result)
            }));
        }
        for label in others {
            let Some(label) = label else {
                let what =
                    "A result that has no name, for example because it only goes to a data store";
                self.leave(what, node);
                continue;
            };
            if !results.iter().any(|one| one["label"] == label.as_str()) {
                results.push(json!({"label": label}));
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
