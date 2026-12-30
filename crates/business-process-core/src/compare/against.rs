//! What differs between two definitions of a process.

use std::collections::BTreeSet;

use serde_json::Value;

use super::sides::{GROUPS, Match, Matches, Side, names_nobody, with_quotes, without_quotes};
use super::suggest::Suggesting;
use super::{
    CONDITION, Difference, EXTRA, Found, MISSING, ORDER, Open, PERFORMER, Said, by_name, in_list,
    listed, named, plain, quoted,
};
use crate::Records;
use crate::log::flow::Relation;
use crate::outcomes::{date, meaning};
use crate::records::Record;
use crate::rules::{comparable, shown};

const LEFT: &str = "These names are only on one side. Some may mean the same under other names";
const REST: &str = " (a person said that none of the other names left means the same)";

/// Two definitions of a process, and what they have in common.
struct Pair<'a, 'c> {
    records: &'a Records,
    sides: [&'c Side<'a>; 2],
    matches: &'c Matches<'a>,
}

/// Adds what differs between two definitions.
pub(super) fn compare<'a>(
    records: &'a Records,
    sides: [&Side<'a>; 2],
    matches: &Matches<'a>,
    found: &mut Found<'a>,
) {
    let pair = Pair {
        records,
        sides,
        matches,
    };
    pair.rest(found);
    pair.order(found);
    for both in &matches.both {
        pair.performer(both, found);
        match both.ours.kind() {
            "decision-point" => pair.outcomes(both, found),
            "process-rule" => pair.wording(both, found),
            _ => {},
        }
    }
}

/// What a source says that has a record.
pub(super) fn has(record: &Record) -> String {
    let kind = match record.kind() {
        "decision-point" => "a decision",
        "process-event" => "an event",
        "process-exception" => "an exception",
        "process-rule" => "a rule",
        _ => "an activity",
    };
    format!("{} is {kind}", named(record))
}

/// The question whether a record belongs to the process.
fn is_part(record: &Record) -> String {
    format!("Is {} part of the process?", named(record))
}

impl<'a> Pair<'a, '_> {
    fn titles(&self) -> [String; 2] {
        self.sides.map(Side::title)
    }

    /// Adds a difference between these two definitions.
    fn add(&self, found: &mut Found<'a>, difference: Difference<'a>) {
        found.add(difference, self.titles());
    }

    /// Something that both state in words that are not the same.
    fn unsure(
        &self,
        found: &mut Found<'a>,
        elements: impl IntoIterator<Item = &'a Record>,
        what: &str,
        [ours, theirs]: [String; 2],
    ) {
        let [our_title, their_title] = self.titles();
        let why = format!("{what}: {ours} in {our_title}; {theirs} in {their_title}");
        found.unsure(elements, why);
    }

    /// What only one of the two has.
    fn rest(&self, found: &mut Found<'a>) {
        let of = |all: &[&'a Record], kinds: &[&str]| -> Vec<&'a Record> {
            let all = all.iter().copied();
            all.filter(|one| kinds.contains(&one.kind())).collect()
        };
        let names = |all: &[&Record]| all.iter().map(|one| in_list(one)).collect::<Vec<_>>();
        for kinds in GROUPS {
            let ours = of(&self.matches.ours, kinds);
            let theirs = of(&self.matches.theirs, kinds);
            let are_both = !ours.is_empty() && !theirs.is_empty();
            if are_both && !self.matches.rest_differs {
                let suggesting = Suggesting::new(self.records, self.sides, self.matches);
                let names = [names(&ours), names(&theirs)];
                found.open.push(Open {
                    suggestions: suggesting.pairs(&ours, &theirs),
                    elements: by_name(ours.into_iter().chain(theirs)),
                    why: LEFT.to_owned(),
                    lists: self.titles().into_iter().zip(names).collect(),
                });
                continue;
            }
            let more = if are_both { REST } else { "" };
            for one in ours {
                self.add(found, self.missing(one, more));
            }
            for one in theirs {
                self.add(found, self.extra(one, more));
            }
        }
    }

    fn lacks(&self, side: &Side<'a>, element: &Record, more: &str) -> Said<'a> {
        let text = format!("{} does not have {}{more}", side.title(), named(element));
        without_quotes(self.records, &[side.definition], &text)
    }

    fn missing(&self, element: &'a Record, more: &str) -> Difference<'a> {
        let [_, other] = self.sides;
        Difference {
            kind: MISSING,
            topic: String::new(),
            name: is_part(element),
            ours: vec![element],
            theirs: Vec::new(),
            we_say: with_quotes(self.records, element, &has(element), ""),
            they_say: vec![(other.definition, self.lacks(other, element, more))],
        }
    }

    fn extra(&self, element: &'a Record, more: &str) -> Difference<'a> {
        let [first, other] = self.sides;
        let theirs = with_quotes(self.records, element, &has(element), "");
        let name = Some(element.text("name")).filter(|name| !name.trim().is_empty());
        let name = name.unwrap_or(&element.urn);
        Difference {
            kind: EXTRA,
            topic: format!("{} {}", element.kind(), plain(name)),
            name: is_part(element),
            ours: Vec::new(),
            theirs: vec![element],
            we_say: self.lacks(first, element, more),
            they_say: vec![(other.definition, theirs)],
        }
    }

    /// Who does an activity or takes a decision.
    fn performer(&self, both: &Match<'a>, found: &mut Found<'a>) {
        let (link, does, done) = match both.ours.kind() {
            "process-activity" => ("activity-performed-by", ["does", "do"], "done"),
            "decision-point" => ("decided-by", ["decides", "decide"], "decided"),
            _ => return,
        };
        let people = [both.ours, both.theirs].map(|one| self.records.targets(one, link));
        let [ours, theirs] = &people;
        let Some(is_sure) = self.matches.differ([ours, theirs], self.sides) else {
            let named = [ours, theirs].map(|of| of.iter().any(|one| !names_nobody(one)));
            let open = [ours, theirs].map(|of| of.iter().any(|one| names_nobody(one)));
            if named[0] != named[1] {
                let why = "only one side says who does it";
                found.left.add(why, [both.ours, both.theirs]);
            } else if open[0] != open[1] || self.known_names(ours) != self.known_names(theirs) {
                let why = "one side leaves open who else does it";
                found.left.add(why, [both.ours, both.theirs]);
            }
            return;
        };
        let names = people.each_ref().map(|of| {
            let names: BTreeSet<String> = of.iter().map(|r| r.text("name").to_owned()).collect();
            names.into_iter().collect::<Vec<_>>()
        });
        let [our_names, their_names] = &names;
        if !is_sure {
            let [our_title, their_title] = self.titles();
            let why = format!(
                "{} is {done} by {} in {our_title} and by {} in {their_title}. These may be names of the same",
                named(both.ours),
                listed(our_names),
                listed(their_names)
            );
            found.unsure([both.ours, both.theirs], why);
            return;
        }
        let [one, several] = does;
        let says = |names: &[String], of: &Record| {
            let does = if names.len() == 1 { one } else { several };
            format!("{} {does} {}", listed(names), named(of))
        };
        let name = format!("Who {one} {}?", named(both.ours));
        let ours = says(our_names, both.ours);
        let theirs = says(their_names, both.theirs);
        let same = self.matches.called_same(&names.concat());
        let more = format!("{}{same}", self.matches.stated(&[both.theirs]));
        let kind = (PERFORMER, String::new());
        self.differ(found, both, kind, name, [&ours, &theirs, &more]);
    }

    /// The names of those that are somebody, in a form that is the same for the same one.
    fn known_names(&self, of: &[&Record]) -> BTreeSet<String> {
        let known = of.iter().filter(|one| !names_nobody(one));
        let names = known.map(|one| self.matches.canonical(one.text("name")));
        names.collect()
    }

    /// Adds a difference in what both say about one record. `more` ends the claim of the other one.
    fn differ(
        &self,
        found: &mut Found<'a>,
        both: &Match<'a>,
        (kind, topic): (&'static str, String),
        name: String,
        [ours, theirs, more]: [&str; 3],
    ) {
        let [_, other] = self.sides;
        let theirs = with_quotes(self.records, both.theirs, theirs, more);
        let difference = Difference {
            kind,
            topic,
            name,
            ours: vec![both.ours],
            theirs: vec![both.theirs],
            we_say: with_quotes(self.records, both.ours, ours, ""),
            they_say: vec![(other.definition, theirs)],
        };
        self.add(found, difference);
    }

    fn wording(&self, both: &Match<'a>, found: &mut Found<'a>) {
        let words = |rule: &Record| {
            let words = rule.list("statements").iter().map(shown);
            words.collect::<Vec<_>>().join(" ")
        };
        let words = [words(both.ours), words(both.theirs)];
        let what = format!("{} is in other words", named(both.ours));
        self.in_other_words(found, both, &what, words);
    }

    /// Two wordings, which may mean the same.
    fn in_other_words(
        &self,
        found: &mut Found<'a>,
        both: &Match<'a>,
        what: &str,
        words: [String; 2],
    ) {
        let [ours, theirs] = &words;
        if plain(ours) != plain(theirs) {
            let words = words.map(|one| quoted(&one));
            self.unsure(found, [both.ours, both.theirs], what, words);
        }
    }

    /// The outcomes of a decision.
    fn outcomes(&self, both: &Match<'a>, found: &mut Found<'a>) {
        let label = |outcome: &Value| plain(&shown(&outcome["label"]));
        let (ours, theirs) = (both.ours.list("outcomes"), both.theirs.list("outcomes"));
        let without = |of: &[Value], others: &[Value]| -> Vec<String> {
            let is_other = |one: &&Value| !others.iter().any(|other| label(other) == label(one));
            let left = of.iter().filter(is_other);
            left.map(|one| quoted(&shown(&one["label"]))).collect()
        };
        let (one, other) = (without(ours, theirs), without(theirs, ours));
        if one.is_empty() || other.is_empty() {
            let is_ours = !one.is_empty();
            for label in one.into_iter().chain(other) {
                self.outcome_of_one(both, found, &label, is_ours);
            }
        } else {
            let what = format!(
                "{} has outcomes that may be the same under other names",
                named(both.ours)
            );
            let labels = [one.join(", "), other.join(", ")];
            self.unsure(found, [both.ours, both.theirs], &what, labels);
        }
        for one in ours {
            if let Some(other) = theirs.iter().find(|other| label(other) == label(one)) {
                self.leads(both, found, [one, other]);
                self.condition(both, found, [one, other]);
            }
        }
    }

    /// An outcome that only one of the two has.
    fn outcome_of_one(&self, both: &Match<'a>, found: &mut Found<'a>, label: &str, is_ours: bool) {
        let [_, other] = self.sides;
        let says = |decision: &Record, has_it: bool, more: &str| {
            if has_it {
                let text = format!("{} has the outcome {label}", named(decision));
                with_quotes(self.records, decision, &text, more)
            } else {
                let text = format!("{} has no outcome {label}{more}", named(decision));
                without_quotes(self.records, &[decision], &text)
            }
        };
        let more = self.matches.stated(&[both.theirs]);
        let difference = Difference {
            kind: CONDITION,
            topic: format!("outcome {}", plain(label)),
            name: format!("Does {} have the outcome {label}?", named(both.ours)),
            ours: vec![both.ours],
            theirs: vec![both.theirs],
            we_say: says(both.ours, is_ours, ""),
            they_say: vec![(other.definition, says(both.theirs, !is_ours, &more))],
        };
        self.add(found, difference);
    }

    /// Where one outcome leads.
    fn leads(&self, both: &Match<'a>, found: &mut Found<'a>, [one, other]: [&Value; 2]) {
        let target = |decision: &Record, outcome: &Value| {
            let name = comparable(outcome["target_id"].as_str()?);
            let mut next = self.records.targets(decision, "followed-by").into_iter();
            next.find(|to| comparable(to.name()) == name)
        };
        let targets = (target(both.ours, one), target(both.theirs, other));
        let pair = [both.ours, both.theirs];
        let (Some(ours), Some(theirs)) = targets else {
            let why = "an outcome does not say where it leads";
            found.left.add(why, pair);
            return;
        };
        let mut matched = self.matches.both.iter();
        let is_matched = matched.any(|m| m.theirs.path == theirs.path);
        let same = self.matches.of(ours);
        if same.is_some_and(|same| same.path == theirs.path) {
            return;
        }
        if !is_matched || same.is_none() {
            let why = "an outcome leads to a step that has no match or is not compared";
            found.left.add(why, pair);
            return;
        }
        let label = quoted(&shown(&one["label"]));
        let says = |decision: &Record, to: &Record| {
            format!("{label} of {} leads to {}", named(decision), named(to))
        };
        let says = [says(both.ours, ours), says(both.theirs, theirs)];
        let matched: Vec<&Record> = [both.theirs, theirs].into_iter().chain(same).collect();
        self.when(both, found, ["way", &label], &says, &matched);
    }

    /// Adds a difference about when an outcome applies, or where it leads. It rests on what is the
    /// same as the `matched` records.
    fn when(
        &self,
        both: &Match<'a>,
        found: &mut Found<'a>,
        [what, label]: [&str; 2],
        [ours, theirs]: &[String; 2],
        matched: &[&Record],
    ) {
        let name = format!("When does {} lead to {label}?", named(both.ours));
        let kind = (CONDITION, format!("{what} {}", plain(label)));
        let more = self.matches.stated(matched);
        self.differ(found, both, kind, name, [ours, theirs, &more]);
    }

    /// When one outcome applies.
    fn condition(&self, both: &Match<'a>, found: &mut Found<'a>, [one, other]: [&Value; 2]) {
        let label = quoted(&shown(&one["label"]));
        let decision = named(both.ours);
        let (our_test, their_test) = (&one["test"], &other["test"]);
        if says_when(one) != says_when(other) {
            let why = "the two sides do not say in the same way when an outcome applies";
            found.left.add(why, [both.ours, both.theirs]);
        }
        let in_words = |found: &mut Found<'a>, more: &str| {
            let text = |outcome: &Value| {
                let text = outcome["condition"].as_str().map(str::to_owned);
                text.filter(|text| !text.trim().is_empty())
            };
            if let (Some(ours), Some(theirs)) = (text(one), text(other)) {
                let what =
                    format!("The condition of {label} in {decision} is in other words{more}");
                self.in_other_words(found, both, &what, [ours, theirs]);
            }
        };
        let (Some(ours), Some(theirs)) = (meaning(our_test), meaning(their_test)) else {
            in_words(found, "");
            return;
        };
        if ours == theirs {
            // The words can say more than the test, such as a limit
            in_words(found, ", although its test is the same");
            return;
        }
        if ours.0 == theirs.0 && is_exact(our_test) && is_exact(their_test) {
            let says = |decision: &Record, test: &Value| {
                format!("{label} of {} applies if {}", named(decision), words(test))
            };
            let says = [says(both.ours, our_test), says(both.theirs, their_test)];
            self.when(both, found, ["test", &label], &says, &[both.theirs]);
        } else {
            let what = format!("The test of {label} in {decision} is not the same");
            let says = [words(our_test), words(their_test)];
            self.unsure(found, [both.ours, both.theirs], &what, says);
        }
    }

    /// Which step comes first.
    fn order(&self, found: &mut Found<'a>) {
        let [Some(ours), Some(theirs)] = self.sides.map(|side| side.order.as_ref()) else {
            let why = "at least one of the two has no fixed order, so the order is not compared";
            found.left.add(why, self.sides.map(|side| side.definition));
            return;
        };
        let is_step =
            |m: &&Match<'a>| !matches!(m.ours.kind(), "process-rule" | "process-exception");
        let steps: Vec<&Match<'a>> = self.matches.both.iter().filter(is_step).collect();
        let pairs = steps.iter().enumerate().flat_map(|(place, one)| {
            let others = steps.iter().skip(place + 1);
            others.map(|other| Turned {
                one,
                other,
                says: [
                    ours.relation(one.ours, other.ours),
                    theirs.relation(one.theirs, other.theirs),
                ],
            })
        });
        let differs = |pair: &Turned<'_, '_>| {
            let [ours, theirs] = pair.says;
            ours != theirs
        };
        let (sure, open): (Vec<_>, Vec<_>) =
            (pairs.filter(differs)).partition(|pair| pair.says.iter().all(|says| says.is_known()));
        for group in connected(sure) {
            self.add(found, self.turned(&group));
        }
        for group in connected(open) {
            let all = group.iter().flat_map(|turned| [turned.one, turned.other]);
            let all = all.flat_map(|m| [m.ours, m.theirs]);
            self.unsure(found, all, "The order is not the same", said(&group));
        }
    }

    fn turned(&self, group: &[Turned<'a, '_>]) -> Difference<'a> {
        let [_, other] = self.sides;
        let all = group.iter().flat_map(|turned| [turned.one, turned.other]);
        let ours = by_name(all.map(|m| m.ours));
        let same = |ours: &&'a Record| self.matches.of(ours);
        let theirs: Vec<&Record> = ours.iter().filter_map(same).collect();
        let names: Vec<String> = ours.iter().map(|one| named(one)).collect();
        let [we, they] = said(group);
        let they = format!("{they}{}", self.matches.stated(&theirs));
        let they = without_quotes(self.records, &theirs, &they);
        Difference {
            kind: ORDER,
            topic: "of steps".to_owned(),
            name: format!("In which order are {}?", listed(&names)),
            we_say: without_quotes(self.records, &ours, &we),
            they_say: vec![(other.definition, they)],
            ours,
            theirs,
        }
    }
}

/// How an outcome says when it applies: in words, as a test, or as the default.
fn says_when(outcome: &Value) -> [bool; 3] {
    let condition = outcome["condition"].as_str().unwrap_or_default();
    let has_words = !condition.trim().is_empty();
    [
        has_words,
        outcome["test"].is_object(),
        outcome["is_default"] == true,
    ]
}

/// Two steps whose order is not the same on both sides.
struct Turned<'a, 'm> {
    one: &'m Match<'a>,
    other: &'m Match<'a>,
    says: [Relation; 2],
}

/// The pairs in groups: two of them are in one group if they have a step in common.
fn connected<'a, 'm>(pairs: Vec<Turned<'a, 'm>>) -> Vec<Vec<Turned<'a, 'm>>> {
    let steps = |pair: &Turned<'a, 'm>| [pair.one, pair.other].map(|m| m.ours.path.as_str());
    let mut groups: Vec<Vec<Turned<'a, 'm>>> = Vec::new();
    for pair in pairs {
        let own = steps(&pair);
        let touches = |group: &Vec<Turned<'a, 'm>>| {
            let mut all = group.iter().flat_map(steps);
            all.any(|step| own.contains(&step))
        };
        let (near, far): (Vec<_>, Vec<_>) = groups.into_iter().partition(touches);
        groups = far;
        let mut group: Vec<Turned<'a, 'm>> = near.into_iter().flatten().collect();
        group.push(pair);
        group.sort_by_key(|turned| (turned.one.ours.name(), turned.other.ours.name()));
        groups.push(group);
    }
    groups
}

/// What each side says about the order of these pairs.
fn said(group: &[Turned<'_, '_>]) -> [String; 2] {
    let line = |one: &Record, other: &Record, says: Relation| {
        let (one, other) = (named(one), named(other));
        match says {
            Relation::Before => format!("{one} comes before {other}"),
            Relation::After => format!("{other} comes before {one}"),
            Relation::Beside => format!("{one} and {other} run at the same time"),
            Relation::Loop => format!("{one} and {other} are in a loop"),
            Relation::Apart => format!("no way leads from {one} to {other} or back"),
        }
    };
    let ours = group.iter().map(|turned| {
        let [says, _] = turned.says;
        line(turned.one.ours, turned.other.ours, says)
    });
    let theirs = group.iter().map(|turned| {
        let [_, says] = turned.says;
        line(turned.one.theirs, turned.other.theirs, says)
    });
    [
        ours.collect::<Vec<_>>().join("; "),
        theirs.collect::<Vec<_>>().join("; "),
    ]
}

/// The values that a test compares with.
fn values(test: &Value) -> &[Value] {
    let value = &test["value"];
    value
        .as_array()
        .map_or_else(|| std::slice::from_ref(value), Vec::as_slice)
}

/// Whether a test compares only with numbers, dates, and true or false, which have no second name.
fn is_exact(test: &Value) -> bool {
    let mut values = values(test).iter();
    values.all(|one| one.is_number() || one.is_boolean() || date(one).is_some())
}

/// A test as a person says it.
fn words(test: &Value) -> String {
    let values: Vec<String> = values(test).iter().map(shown).collect();
    let (how, values) = match test["operator"].as_str().unwrap_or_default() {
        "equal" => ("is", values.join(", ")),
        "not-equal" => ("is not", values.join(", ")),
        "less" => ("is less than", values.join(", ")),
        "greater" => ("is greater than", values.join(", ")),
        "between" => ("is between", listed(&values)),
        "one-of" => ("is one of", values.join(", ")),
        other => (other, values.join(", ")),
    };
    format!("{} {how} {values}", shown(&test["input"]))
}
