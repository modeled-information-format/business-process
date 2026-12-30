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

/// Whether FEEL can only read this text as a name.
fn is_name(text: &str) -> bool {
    let is_word = |word: &str| {
        word.chars()
            .all(|sign| sign.is_alphanumeric() || sign == '_')
            && !KEPT.contains(&word)
    };
    let is_first = |sign: char| sign.is_alphabetic() || sign == '_';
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

fn value(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if is_date(text) => Some(format!("date(\"{text}\")")),
        Value::String(text) => {
            let text = text.replace('\\', "\\\\").replace('"', "\\\"");
            Some(format!(
                "\"{}\"",
                text.replace('\n', "\\n").replace('\r', "\\r")
            ))
        },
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
        "between" => {
            let [low, high] = test["value"].as_array()?.as_slice() else {
                return None;
            };
            return Some(format!("{input} in [{}..{}]", value(low)?, value(high)?));
        },
        "one-of" => {
            let all = test["value"].as_array()?.iter().map(value);
            let all: Vec<String> = all.collect::<Option<_>>()?;
            return Some(format!("{input} in ({})", all.join(", ")));
        },
        _ => return None,
    };
    Some(format!("{input} {sign} {}", value(&test["value"])?))
}
