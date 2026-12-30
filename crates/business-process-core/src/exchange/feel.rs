//! The test of an outcome as an expression in FEEL, the language of DMN.

use std::collections::BTreeSet;

use jiff::civil::Date;
use serde_json::{Value, json};

pub(super) const LANGUAGE: &str = "https://www.omg.org/spec/DMN/20240513/FEEL/";

/// Words that mean something in FEEL, so that a name with one of them can be read in another way.
const KEPT: [&str; 21] = [
    "and",
    "between",
    "date",
    "else",
    "every",
    "external",
    "false",
    "for",
    "function",
    "if",
    "in",
    "instance",
    "not",
    "null",
    "of",
    "or",
    "return",
    "satisfies",
    "some",
    "then",
    "true",
];

/// Whether a name in FEEL can begin with this sign. These are the ranges of its grammar, without `?`.
const fn is_first(sign: char) -> bool {
    matches!(sign,
        'A'..='Z' | '_' | 'a'..='z' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}'
        | '\u{f8}'..='\u{2ff}' | '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}'
        | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}'
        | '\u{3001}'..='\u{d7ff}' | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}'
        | '\u{10000}'..='\u{effff}')
}

/// Whether FEEL can only read this text as a name.
fn is_name(text: &str) -> bool {
    let is_word = |word: &str| {
        word.chars()
            .all(|sign| is_first(sign) || sign.is_ascii_digit())
            && !KEPT.contains(&word)
    };
    text.starts_with(is_first)
        && text
            .split(' ')
            .all(|word| !word.is_empty() && is_word(word))
}

fn is_date(text: &str) -> bool {
    let is_right = |(place, sign): (usize, char)| match place {
        4 | 7 => sign == '-',
        _ => sign.is_ascii_digit(),
    };
    text.len() == 10 && text.chars().enumerate().all(is_right)
}

/// A text in quotes.
pub(super) fn text(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    let text = text.replace('\n', "\\n").replace('\r', "\\r");
    format!("\"{text}\"")
}

/// The type of a value, or of all values in a list.
pub(super) fn kind(value: &Value) -> Option<&'static str> {
    match value {
        Value::String(text) if is_date(text) => Some("date"),
        Value::String(_) => Some("string"),
        Value::Number(_) => Some("number"),
        Value::Bool(_) => Some("boolean"),
        Value::Array(all) => {
            let first = all.first().and_then(kind)?;
            all.iter()
                .all(|one| kind(one) == Some(first))
                .then_some(first)
        },
        _ => None,
    }
}

/// A name that FEEL can read in one way only: the text itself if it is such a name.
pub(super) fn name(label: &str) -> String {
    if is_name(label) {
        return label.to_owned();
    }
    let signs = label.chars();
    let mut name: String = signs
        .map(|sign| {
            if is_first(sign) || sign.is_ascii_digit() {
                sign
            } else {
                '_'
            }
        })
        .collect();
    if !is_name(&name) {
        name.insert(0, '_');
    }
    name
}

/// A name for a decision: the signs that a name in FEEL cannot have are `_`.
pub(super) fn title(label: &str) -> String {
    let is_allowed = |sign: char| {
        is_first(sign)
            || sign.is_ascii_digit()
            || matches!(sign, '?' | ' ' | '.' | '/' | '-' | '\u{2019}' | '+' | '*')
    };
    let signs = label.trim().chars();
    let mut name: String = signs
        .map(|sign| if is_allowed(sign) { sign } else { '_' })
        .collect();
    let is_kept = name
        .split(' ')
        .next()
        .is_some_and(|word| KEPT.contains(&word));
    if is_kept || !name.starts_with(is_first) {
        name.insert(0, '_');
    }
    name
}

/// The test as a cell of a decision table, or nothing if FEEL has no way to write it.
pub(super) fn cell(test: &Value) -> Option<String> {
    let given = &test["value"];
    match test["operator"].as_str()? {
        "equal" => value(given),
        // A value that is missing would meet `not(v)`
        "not-equal" => Some(format!("not(null, {})", value(given)?)),
        "less" => Some(format!("< {}", value(given)?)),
        "greater" => Some(format!("> {}", value(given)?)),
        "between" => range(given),
        "one-of" => list(given),
        _ => None,
    }
}

fn range(given: &Value) -> Option<String> {
    let [low, high] = given.as_array()?.as_slice() else {
        return None;
    };
    Some(format!("[{}..{}]", value(low)?, value(high)?))
}

fn list(given: &Value) -> Option<String> {
    let all = given.as_array()?.iter().map(value);
    let all: Vec<String> = all.collect::<Option<_>>()?;
    Some(all.join(", "))
}

/// A value as FEEL writes it.
pub(super) fn value(value: &Value) -> Option<String> {
    match value {
        Value::String(one) if is_date(one) => Some(format!("date(\"{one}\")")),
        Value::String(one) => Some(text(one)),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

/// The test, or nothing if FEEL has no way to write it.
pub(super) fn expression(test: &Value) -> Option<String> {
    let input = test["input"].as_str().filter(|input| is_name(input))?;
    let sign = match test["operator"].as_str()? {
        "equal" => "=",
        "not-equal" => "!=",
        "less" => "<",
        "greater" => ">",
        "between" => return Some(format!("{input} in {}", range(&test["value"])?)),
        "one-of" => return Some(format!("{input} in ({})", list(&test["value"])?)),
        _ => return None,
    };
    Some(format!("{input} {sign} {}", value(&test["value"])?))
}

/// The test that [`expression`] writes as this text, or nothing if it writes none so.
pub(super) fn test(text: &str) -> Option<Value> {
    const SIGNS: [(&str, &str); 5] = [
        (" != ", "not-equal"),
        (" = ", "equal"),
        (" < ", "less"),
        (" > ", "greater"),
        (" in ", ""),
    ];
    let read = |(sign, operator): (&str, &str)| {
        let (input, rest) = text.split_once(sign)?;
        let (operator, value) = match rest.chars().next()? {
            '[' if operator.is_empty() => ("between", values(rest, "..", ']')?),
            '(' if operator.is_empty() => ("one-of", values(rest, ", ", ')')?),
            _ => (operator, only(rest)?),
        };
        let found = json!({"input": input, "operator": operator, "value": value});
        // Whatever was read too kindly gives another text
        let is_same = expression(&found).as_deref() == Some(text);
        (is_same && is_allowed(operator, &found["value"])).then_some(found)
    };
    SIGNS.into_iter().find_map(read)
}

/// Whether the ontology allows the value for this operator.
fn is_allowed(operator: &str, value: &Value) -> bool {
    let is_right = |one: &Value| match one {
        Value::String(text) if is_date(text) => text.parse::<Date>().is_ok(),
        Value::String(text) => !text.is_empty(),
        _ => true,
    };
    let is_measure = || matches!(kind(value), Some("number" | "date"));
    let all = value.as_array().map_or(&[][..], Vec::as_slice);
    match operator {
        "less" | "greater" => is_measure() && is_right(value),
        "between" => all.len() == 2 && is_measure() && all.iter().all(is_right),
        "one-of" => {
            let mut seen = BTreeSet::new();
            let mut is_new = |one: &Value| {
                let number = one.as_f64().map(|number| number.to_string());
                seen.insert(number.unwrap_or_else(|| one.to_string()))
            };
            kind(value).is_some() && all.iter().all(|one| is_right(one) && is_new(one))
        },
        _ => is_right(value),
    }
}

fn only(text: &str) -> Option<Value> {
    let (value, rest) = first(text)?;
    rest.is_empty().then_some(value)
}

/// The values between the brackets around the text.
fn values(text: &str, between: &str, end: char) -> Option<Value> {
    let mut rest = text.get(1..)?.strip_suffix(end)?;
    let mut all = Vec::new();
    loop {
        let (value, after) = first(rest)?;
        all.push(value);
        if after.is_empty() {
            return Some(Value::Array(all));
        }
        rest = after.strip_prefix(between)?;
    }
}

/// The value at the start of the text, and what follows it.
fn first(text: &str) -> Option<(Value, &str)> {
    if let Some(rest) = text.strip_prefix("date(") {
        let (date, rest) = quoted(rest)?;
        return Some((Value::String(date), rest.strip_prefix(')')?));
    }
    if text.starts_with('"') {
        let (value, rest) = quoted(text)?;
        return Some((Value::String(value), rest));
    }
    // A number can have a dot, but the two dots of a range end it
    let is_end = |(place, sign): &(usize, char)| {
        let after = text.get(*place..);
        *sign == ',' || after.is_some_and(|after| after.starts_with(".."))
    };
    let end = text.char_indices().find(is_end).map(|(place, _)| place);
    let (value, rest) = text.split_at_checked(end.unwrap_or(text.len()))?;
    let value: Value = serde_json::from_str(value).ok()?;
    (value.is_number() || value.is_boolean()).then_some((value, rest))
}

fn quoted(text: &str) -> Option<(String, &str)> {
    let text = text.strip_prefix('"')?;
    let mut found = String::new();
    let mut signs = text.char_indices();
    while let Some((place, sign)) = signs.next() {
        match sign {
            '"' => return Some((found, text.get(place + 1..)?)),
            '\\' => found.push(match signs.next()?.1 {
                'n' => '\n',
                'r' => '\r',
                other => other,
            }),
            _ => found.push(sign),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{expression, test};

    #[test]
    fn every_test_that_is_written_is_read_back() {
        let tests = [
            ("equal", json!("a \"b\" \\ != c\nd, e")),
            ("not-equal", json!(true)),
            ("less", json!("2026-12-29")),
            ("greater", json!(-2.5)),
            ("between", json!([1, 2.5])),
            ("between", json!(["2026-01-01", "2026-12-31"])),
            ("one-of", json!(["a, b", "c)", "\""])),
            ("one-of", json!([1, 2])),
        ];
        for (operator, value) in tests {
            let given = json!({"input": "Match result", "operator": operator, "value": value});
            assert_eq!(test(&expression(&given).unwrap()), Some(given));
        }
    }

    #[test]
    fn what_is_no_test_is_not_read_as_one() {
        let texts = [
            "",
            "Fee",
            "Fee > ",
            "Fee >= 5",
            "Fee > 5 and Paid = true",
            "Fee = Limit",
            "Fee in [1..",
            "Fee in [1..2)",
            "Fee in ()",
            "Fee (USD) > 5",
            "Word = \"a",
            "Fee > [1..2]",
            "Word = \"\"",
            "Word < \"M\"",
            "Word in [\"a\"..\"b\"]",
            "Paid > true",
            "Fee in [1..date(\"2026-12-29\")]",
            "Fee in (1, \"a\")",
            "Fee in (1, 1.0)",
            "Word in (\"a\", \"\")",
            "Word in (\"a\", \"a\")",
            "Due > date(\"2026-13-45\")",
        ];
        for text in texts {
            assert_eq!(test(text), None, "{text}");
        }
    }
}
