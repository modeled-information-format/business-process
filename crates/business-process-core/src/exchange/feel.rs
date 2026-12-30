//! The test of an outcome as an expression in FEEL, the language of DMN.

use serde_json::Value;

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
