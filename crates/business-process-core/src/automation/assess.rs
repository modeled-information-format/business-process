//! Whether an activity or a decision should be automated, as far as its records tell.

use std::cmp::Reverse;

use jiff::Timestamp;
use serde_json::{Value, json};

use crate::Records;
use crate::log::record::{plain, uuid, yaml};
use crate::parts::governed;
use crate::records::Record;
use crate::rules::shown;

/// What to do with the work. A later one is a stronger reason against automation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Advice {
    Automate,
    Assist,
    SimplifyFirst,
    KeepWithPerson,
}

impl Advice {
    const fn name(self) -> &'static str {
        match self {
            Self::Automate => "automate",
            Self::Assist => "assist",
            Self::SimplifyFirst => "simplify-first",
            Self::KeepWithPerson => "keep-with-person",
        }
    }
}

/// One thing that was weighed.
#[derive(Debug)]
struct Factor {
    name: &'static str,
    rating: String,
    /// The records and fields that show it.
    basis: String,
    advice: Advice,
}

/// Why there is no assessment.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssessmentError {
    /// No activity or decision has this `entity_id`.
    #[error("no activity or decision of the records has the entity_id '{id}'")]
    Unknown {
        /// The `entity_id`.
        id: String,
    },
    /// The new record would have the `entity_id` of another one.
    #[error("the new record would have the entity_id '{id}', which another record has")]
    Taken {
        /// The `entity_id`.
        id: String,
    },
}

impl AssessmentError {
    /// What to do about it.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Unknown { .. } => "name the entity_id of a process-activity or a decision-point",
            Self::Taken { .. } => "remove the older assessment, or give it an entity_id of its own",
        }
    }
}

/// What to do with one activity or decision, and why.
#[derive(Debug)]
pub struct Assessment<'a> {
    of: &'a Record,
    factors: Vec<Factor>,
    /// The records that the factors rest on, beside the one that is assessed.
    behind: Vec<&'a Record>,
}

/// Weighs what the records say about one activity or decision.
///
/// # Errors
///
/// Fails if no activity or decision has this `entity_id`.
pub fn assess<'a>(records: &'a Records, id: &str) -> Result<Assessment<'a>, AssessmentError> {
    let is_work = |one: &&Record| matches!(one.kind(), "process-activity" | "decision-point");
    let of = records.by_id(id).filter(is_work);
    let of = of.ok_or_else(|| AssessmentError::Unknown { id: id.to_owned() })?;
    let mut found = Assessment {
        of,
        factors: Vec::new(),
        behind: Vec::new(),
    };
    if of.kind() == "decision-point" {
        found.judgment();
        found.tests();
    } else {
        found.kind_of_work();
        found.undoing();
        found.outputs();
    }
    found.settled();
    found.disagreements(records);
    found.duties(records);
    found.exceptions(records);
    found.volume(records);
    Ok(found)
}

/// The names of records as one text.
fn names(of: &[&Record]) -> String {
    let names: Vec<&str> = of.iter().map(|one| one.name()).collect();
    names.join(", ")
}

impl<'a> Assessment<'a> {
    fn add(&mut self, factor: &'static str, rating: &str, basis: String, advice: Advice) {
        self.factors.push(Factor {
            name: factor,
            rating: rating.to_owned(),
            basis,
            advice,
        });
    }

    fn judgment(&mut self) {
        let needed = self.of.entity()["judgment_needed"].as_bool();
        let (rating, advice) = match needed {
            Some(true) => ("needed", Advice::KeepWithPerson),
            Some(false) => ("not needed", Advice::Automate),
            None => ("not stated", Advice::Automate),
        };
        self.add("Judgment", rating, "judgment_needed".to_owned(), advice);
    }

    /// Whether a program can choose each outcome.
    fn tests(&mut self) {
        let outcomes = self.of.list("outcomes");
        let is_open =
            |one: &&Value| !one["test"].is_object() && one["is_default"].as_bool() != Some(true);
        let open = outcomes.iter().filter(is_open);
        let open: Vec<String> = open.map(|one| shown(&one["label"])).collect();
        let (rating, basis, advice) = if outcomes.is_empty() || !open.is_empty() {
            let without = if open.is_empty() {
                "no outcomes".to_owned()
            } else {
                format!("no test for {}", open.join(", "))
            };
            ("no", without, Advice::Assist)
        } else {
            (
                "yes",
                "a test for each outcome".to_owned(),
                Advice::Automate,
            )
        };
        self.add("Testable result", rating, basis, advice);
    }

    fn kind_of_work(&mut self) {
        let kind = self.of.text("activity_type");
        let (rating, advice) = match kind {
            "manual" => (
                "by a person without a system, so no program can do it",
                Advice::KeepWithPerson,
            ),
            "" | "not-stated" => (
                "not stated, so somebody has to find out how it is done",
                Advice::SimplifyFirst,
            ),
            other => (other, Advice::Automate),
        };
        self.add("Kind of work", rating, "activity_type".to_owned(), advice);
    }

    /// Whether a mistake can be put right.
    fn undoing(&mut self) {
        let effect = self.of.text("side_effect");
        let can = self.of.entity()["reversible"].as_bool();
        let (rating, advice) = match (effect, can) {
            ("none" | "read" | "draft", _) => ("it changes nothing", Advice::Automate),
            ("", _) => ("not stated what it changes", Advice::Assist),
            (_, Some(true)) => ("it can be undone", Advice::Automate),
            (_, Some(false)) => (
                "it cannot be undone, so a person has the last word",
                Advice::Assist,
            ),
            (_, None) => ("not stated whether it can be undone", Advice::Assist),
        };
        let basis = "side_effect, reversible".to_owned();
        self.add("Undoing it", rating, basis, advice);
    }

    /// Whether a program can tell that the work is done right.
    fn outputs(&mut self) {
        let outputs = self.of.list("work_outputs");
        let has_test = |one: &Value| {
            let values = one["allowed_values"].as_array();
            let text = one["done_when"].as_str().unwrap_or_default();
            !text.trim().is_empty() || values.is_some_and(|values| !values.is_empty())
        };
        let without = outputs.iter().filter(|one| !has_test(one));
        let without: Vec<String> = without.map(|one| shown(&one["label"])).collect();
        let (rating, basis, advice) = if outputs.is_empty() {
            ("no", "no work_outputs".to_owned(), Advice::Assist)
        } else if without.is_empty() {
            let basis = "done_when or allowed_values of each output".to_owned();
            ("yes", basis, Advice::Automate)
        } else {
            let basis = format!("no test for {}", without.join(", "));
            ("no", basis, Advice::Assist)
        };
        self.add("Testable result", rating, basis, advice);
    }

    /// Whether there is one agreed way to do it.
    fn settled(&mut self) {
        let status = self.of.text("status");
        let advice = if status == "confirmed" {
            Advice::Automate
        } else {
            Advice::SimplifyFirst
        };
        let rating = if status.is_empty() {
            "not stated"
        } else {
            status
        };
        self.add("Settled record", rating, "status".to_owned(), advice);
        let open = self.of.list("known_ambiguities").iter().map(shown);
        let open: Vec<String> = open.collect();
        if !open.is_empty() {
            let advice = Advice::SimplifyFirst;
            self.add("Settled terms", "no", open.join("; "), advice);
        }
    }

    fn is_this(&self, one: &Record) -> bool {
        one.path == self.of.path
    }

    fn disagreements(&mut self, records: &'a Records) {
        let is_open = |one: &&Record| {
            let mut about = records.targets(one, "disputes").into_iter();
            one.kind() == "source-disagreement"
                && one.text("resolution_state") == "open"
                && about.any(|about| self.is_this(about))
        };
        let open: Vec<&Record> = records.iter().filter(is_open).collect();
        if !open.is_empty() {
            let advice = Advice::SimplifyFirst;
            self.add("Disagreements", "open", names(&open), advice);
            self.behind.extend(open);
        }
    }

    /// Rules that this work and other work may not be done by the same one.
    fn duties(&mut self, records: &'a Records) {
        let is_about = |one: &&Record| {
            let mut about = governed(records, one).into_iter();
            one.kind() == "process-rule"
                && one.is_current()
                && one.text("order_template") == "separation-of-duties"
                && about.any(|about| self.is_this(about))
        };
        let rules: Vec<&Record> = records.iter().filter(is_about).collect();
        if !rules.is_empty() {
            let advice = Advice::KeepWithPerson;
            self.add("Separation of duties", "required", names(&rules), advice);
            self.behind.extend(rules);
        }
    }

    fn exceptions(&mut self, records: &'a Records) {
        let is_of = |one: &&Record| {
            let mut of = records.targets(one, "exception-of").into_iter();
            one.kind() == "process-exception" && one.is_current() && of.any(|of| self.is_this(of))
        };
        let all: Vec<&Record> = records.iter().filter(is_of).collect();
        if all.is_empty() {
            return;
        }
        let is_refused = |one: &&&Record| one.text("sanctioned") == "no";
        let refused: Vec<&Record> = all.iter().filter(is_refused).copied().collect();
        if refused.is_empty() {
            let rating = "a person has to take these cases";
            self.add("Exceptions", rating, names(&all), Advice::Automate);
        } else {
            let rating = "people do it in a way that the owner does not accept";
            self.add("Exceptions", rating, names(&refused), Advice::SimplifyFirst);
        }
        self.behind.extend(all);
    }

    /// How often it is done, for the person who decides. No number speaks for or against it here.
    fn volume(&mut self, records: &'a Records) {
        let id = self.of.id();
        let count = |run: &Record, list: &str, name: &str| {
            let mut rows = run.list(list).iter();
            let row = rows.find(|row| row[name].as_str() == Some(id));
            row.and_then(|row| row["count"].as_u64())
        };
        let runs = records.iter().filter(|one| one.kind() == "process-run");
        let seen = runs.filter_map(|run| {
            let found = count(run, "activity_counts", "activity_id")
                .or_else(|| count(run, "decision_counts", "decision_id"));
            Some((run, found?))
        });
        let seen: Vec<(&Record, u64)> = seen.collect();
        if seen.is_empty() {
            let basis = "no run counts it".to_owned();
            self.add("Volume", "unknown", basis, Advice::Automate);
            return;
        }
        let counts = seen.iter();
        let counts: Vec<String> = counts
            .map(|(run, count)| format!("{count} times in {}", run.name()))
            .collect();
        let runs = seen.into_iter().map(|(run, _)| run);
        self.behind.extend(runs);
        let basis = "counts of runs".to_owned();
        self.add("Volume", &counts.join(", "), basis, Advice::Automate);
    }

    /// The strongest advice that a factor gives.
    fn advice(&self) -> Advice {
        let all = self.factors.iter().map(|one| one.advice);
        all.max().unwrap_or(Advice::KeepWithPerson)
    }

    /// What should do the work.
    fn execution(&self) -> &'static str {
        if self.advice() != Advice::Automate {
            return "person";
        }
        match (self.of.kind(), self.of.text("activity_type")) {
            ("decision-point", _) | (_, "rule") => "decision-table",
            (_, "model-call") => "model-call",
            (_, "agent") => "agent",
            _ => "code",
        }
    }

    /// The result as JSON. `reasons` are the factors that speak for less than full automation, the strongest first.
    pub fn to_json(&self) -> Value {
        let row = |one: &Factor| json!({"factor": one.name, "rating": one.rating, "basis": one.basis, "points_to": one.advice.name()});
        let against = self.factors.iter();
        let against = against.filter(|one| one.advice != Advice::Automate);
        let mut against: Vec<&Factor> = against.collect();
        against.sort_by_key(|one| Reverse(one.advice));
        json!({
            "activity_id": self.of.name(),
            "name": self.of.text("name"),
            "recommendation": self.advice().name(),
            "recommended_execution": self.execution(),
            "reasons": against.into_iter().map(row).collect::<Value>(),
            "factors": self.factors.iter().map(row).collect::<Value>(),
        })
    }

    /// The assessment as an `automation-assessment` record, with its `entity_id`.
    ///
    /// # Errors
    ///
    /// Fails if one of the records has such an `entity_id` already.
    pub fn to_record(
        &self,
        records: &Records,
        now: Timestamp,
    ) -> Result<(String, String), AssessmentError> {
        let id = format!("ASM-{}", self.of.name());
        if records.by_id(&id).is_some() {
            return Err(AssessmentError::Taken { id });
        }
        let now = now.to_string();
        let day = now.get(..10).unwrap_or_default();
        let name = format!("Should this be automated: {}?", self.of.text("name"));
        let advice = self.advice().name();
        let about = format!("The records speak for: {advice}. A person decides.");
        let mut links = vec![("assesses", self.of)];
        let is_proof = |one: &&&Record| one.kind() == "process-run";
        let proof = self.behind.iter().filter(is_proof);
        links.extend(proof.map(|one| ("evidenced-by", *one)));
        let relationships = links.iter();
        let relationships = relationships.map(|(link, to)| json!({"type": link, "target": to.urn}));
        let factors = self.factors.iter();
        let factors = factors
            .map(|one| json!({"factor": one.name, "rating": one.rating, "basis": one.basis}));
        let front = json!({
            "id": uuid(&json!(["assessment", self.of.urn, day])),
            "type": "episodic",
            "created": now,
            "modified": now,
            "title": name,
            "summary": about,
            "namespace": "_episodic/assessments",
            "ontology": self.of.ontology(),
            "entity": {
                "name": name,
                "entity_type": "automation-assessment",
                "entity_id": id,
                "assessed_on": day,
                "recommendation": advice,
                "recommended_execution": self.execution(),
                "factors": factors.collect::<Value>(),
                "assessor_kind": "code",
            },
            "relationships": relationships.collect::<Value>(),
            "temporal": {"validFrom": now, "recordedAt": now},
            "provenance": {
                "sourceType": "system_generated",
                "sourceRef": self.of.urn,
                "agent": concat!("business-process ", env!("CARGO_PKG_VERSION")),
            },
        });
        let mut text = "---".to_owned();
        yaml(&front, "\n", &mut text);
        text.extend(["\n---\n\n# ", &plain(&name), "\n\n", &plain(&about), "\n\n"]);
        for one in &self.factors {
            let line = format!("{}: {} ({})", one.name, one.rating, one.basis);
            text.extend(["- ", &plain(&line), "\n"]);
        }
        text.push_str("\n## Relationships\n\n");
        for (link, to) in links {
            let name = plain(to.text("name"));
            text.extend(["- ", link, " [", &name, "](", &to.urn, ")\n"]);
        }
        Ok((id, text))
    }
}
