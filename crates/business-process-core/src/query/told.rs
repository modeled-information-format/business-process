//! An answer in plain lines, for a person at a terminal.

use serde_json::Value;

use super::Found;
use crate::rules::shown;

impl Found {
    /// The answer in plain lines.
    pub fn text(&self) -> String {
        let mut lines = match self.asked["ask"].as_str() {
            Some("next") => self.next(),
            Some("paths") => self.paths(),
            Some("steps") => self.answer.iter().map(|row| self.step(row)).collect(),
            Some("nested") => self
                .answer
                .iter()
                .flat_map(|one| self.nested(one))
                .collect(),
            Some("affects") => self
                .answer
                .iter()
                .flat_map(|one| self.affected(one))
                .collect(),
            _ => self.support(),
        };
        lines.extend(self.notes.iter().map(|note| format!("Note: {note}")));
        let problems = self.problems.iter();
        lines.extend(problems.map(|one| format!("Problem in the records: {one}")));
        // A record may hold line ends and other signs that would break the lines
        let lines = lines.iter().map(|one| one.replace(char::is_control, " "));
        lines.fold(String::new(), |text, line| text + &line + "\n")
    }

    /// A record by its identifier and name.
    fn named(&self, id: &str) -> String {
        let name = self.elements.get(id).and_then(|one| one["name"].as_str());
        name.map_or_else(|| id.to_owned(), |name| format!("{id} \"{name}\""))
    }

    fn all_named(&self, ids: &Value) -> Vec<String> {
        texts(ids).map(|id| self.named(id)).collect()
    }

    fn next(&self) -> Vec<String> {
        let start = shown(&self.asked["element"]);
        let mut lines = vec![format!("After {}:", self.named(&start))];
        for way in &self.answer {
            let from = way["from"].as_str().unwrap_or_default();
            let is_far = way["step"].as_i64() > Some(1);
            let after = if is_far {
                format!(" (after {from})")
            } else {
                String::new()
            };
            lines.push(format!("{}. {}{after}", way["step"], self.way(way)));
            lines.extend(self.who(way["to"].as_str()));
        }
        lines.extend(self.quotes(&[&start]));
        lines
    }

    fn paths(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (path, number) in self.answer.iter().zip(1..) {
            let first = path["steps"][0].as_str().unwrap_or_default();
            lines.push(format!("Path {number}: {}", self.named(first)));
            for way in path["ways"].as_array().into_iter().flatten() {
                lines.push(format!("  -> {}", self.way(way)));
                let who = self.who(way["to"].as_str());
                lines.extend(who.map(|who| format!("   {who}")));
            }
        }
        let splits = self
            .elements
            .iter()
            .filter(|(_, one)| one["type"] == "decision-point" && one["direction"] == "split");
        let splits: Vec<&str> = splits.map(|(id, _)| id.as_str()).collect();
        lines.extend(self.quotes(&splits));
        lines
    }

    /// Where a way leads, and when.
    fn way(&self, way: &Value) -> String {
        let to = way["to"]
            .as_str()
            .map_or_else(|| "no recorded activity".to_owned(), |to| self.named(to));
        let part = |name: &str| way[name].as_str().unwrap_or_default();
        let mut line = vec![match part("kind") {
            "into" => format!(
                "{to}, the first step inside {}",
                self.named(part("subprocess"))
            ),
            "return" => format!("{to}, back from inside {}", self.named(part("activity"))),
            "exception" => format!("{to}, if this happens: {}", self.named(part("exception"))),
            _ => to,
        }];
        if !way["after"].is_null() {
            let after = self.all_named(&way["after"]).join(", ");
            line.push(format!(", once {after} is done"));
        }
        let outcome = part("outcome");
        if !outcome.is_empty() {
            line.push(format!(", if \"{outcome}\""));
        }
        if !part("condition").is_empty() {
            line.push(format!(": {}", part("condition")));
        }
        if way["is_default"] == true {
            line.push(" (in all other cases)".to_owned());
        }
        let test = &way["test"];
        if !test.is_null() {
            let (input, operator) = (shown(&test["input"]), shown(&test["operator"]));
            line.push(format!(" [{input} {operator} {}]", shown(&test["value"])));
        }
        if !part("handling").is_empty() {
            line.push(format!(". What is done: {}", part("handling")));
        }
        if !way["also"].is_null() {
            let also = self.all_named(&way["also"]).join(", ");
            line.push(format!(". At the same time: {also}"));
        }
        line.concat()
    }

    fn who(&self, id: Option<&str>) -> Option<String> {
        let one = self.elements.get(id?)?;
        let by = [&one["performed_by"], &one["decided_by"]];
        let by: Vec<String> = by.iter().flat_map(|all| self.all_named(all)).collect();
        (!by.is_empty()).then(|| format!("   by {}", by.join(", ")))
    }

    fn step(&self, row: &Value) -> String {
        let space = space(&row["depth"], 0);
        let element = row["element"].as_str().unwrap_or_default();
        let mut line = format!("{space}{}", self.named(element));
        let by = self.all_named(&row["by"]).join(", ");
        if !by.is_empty() {
            line = format!("{line}, by {by}");
        }
        line
    }

    fn nested(&self, one: &Value) -> Vec<String> {
        let space = space(&one["depth"], 1);
        let part = |name: &str| self.named(one[name].as_str().unwrap_or_default());
        let (activity, process) = (part("activity"), part("subprocess"));
        let steps = self.all_named(&one["steps"]).into_iter();
        let steps = steps.map(|step| format!("{space}  {step}"));
        let first = format!("{space}{activity} is described by {process}:");
        std::iter::once(first).chain(steps).collect()
    }

    fn affected(&self, one: &Value) -> Vec<String> {
        let element = one["element"].as_str().unwrap_or_default();
        let first = format!("{}. {}", one["distance"], self.named(element));
        let because = one["because"].as_array().into_iter().flatten();
        let because = because.map(|why| {
            let part = |name: &str| why[name].as_str().unwrap_or_default();
            let by = format!("{}{}", part("link"), part("field"));
            let value = match part("value") {
                "" => String::new(),
                value => format!(" (\"{value}\")"),
            };
            format!("   {} {by} {}{value}", part("from"), part("to"))
        });
        std::iter::once(first).chain(because).collect()
    }

    fn support(&self) -> Vec<String> {
        self.answer
            .iter()
            .flat_map(|one| self.supported(one))
            .collect()
    }

    fn supported(&self, one: &Value) -> Vec<String> {
        let element = one["element"].as_str().unwrap_or_default();
        let mut lines = vec![self.named(element)];
        let facts = [
            ("Status", "status"),
            ("Strength", "evidence_level"),
            ("Separate sources", "sources"),
        ];
        let facts = facts.iter().filter(|(_, field)| !one[*field].is_null());
        lines.extend(facts.map(|(name, field)| format!("{name}: {}", shown(&one[*field]))));
        lines.extend(self.quotes(&[element]));
        let counts = one["counts"].as_array().into_iter().flatten();
        lines.extend(counts.map(|count| format!("Counted: {count}")));
        let confirmed = one["confirmations"].as_array().into_iter().flatten();
        lines.extend(confirmed.map(|entry| {
            let (role, day) = (shown(&entry["role_id"]), shown(&entry["confirmed_on"]));
            format!("Confirmed by {role} on {day}")
        }));
        lines
    }

    /// The sources behind these records, and the open disagreements about them.
    fn quotes(&self, ids: &[&str]) -> Vec<String> {
        let mut lines = Vec::new();
        for id in ids {
            let one = self.elements.get(*id).unwrap_or(&Value::Null);
            let sources = texts(&one["evidence"]);
            lines.extend(sources.filter_map(|source| self.quote(id, source)));
            lines.extend(texts(&one["disputed_by"]).flat_map(|one| self.dispute(one)));
        }
        lines
    }

    fn quote(&self, id: &str, source: &str) -> Option<String> {
        let item = self.evidence.get(source)?;
        let part = |name: &str| item[name].as_str().unwrap_or_default();
        let place = [part("source_ref"), part("log_ref"), part("locator")];
        let place: Vec<&str> = place.into_iter().filter(|one| !one.is_empty()).collect();
        let words = match (part("exact_quote"), part("run_outcome")) {
            ("", "") => String::new(),
            ("", outcome) => format!(": {outcome}"),
            (quote, _) => format!(": \"{quote}\""),
        };
        let place = place.join(", ");
        Some(format!("Evidence for {id}: {source}, {place}{words}"))
    }

    fn dispute(&self, id: &str) -> Vec<String> {
        let item = self.evidence.get(id).unwrap_or(&Value::Null);
        let first = format!("Disputed: {id}, {}", shown(&item["name"]));
        let claims = item["claims"].as_array().into_iter().flatten();
        let claims = claims.map(|claim| {
            let (words, by) = (shown(&claim["claim"]), shown(&claim["evidence_id"]));
            format!("   {words} ({by})")
        });
        std::iter::once(first).chain(claims).collect()
    }
}

fn texts(all: &Value) -> impl Iterator<Item = &str> {
    all.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The space before a line at this depth, where the outermost lines are at `first`.
fn space(depth: &Value, first: usize) -> String {
    let depth = depth.as_u64().and_then(|depth| usize::try_from(depth).ok());
    "  ".repeat(depth.unwrap_or(first).saturating_sub(first))
}
