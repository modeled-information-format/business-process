//! How a text from a record becomes a part of a sentence.

use serde_json::Value;

use crate::log::record::plain;
use crate::records::Record;

/// A whole line of the text as Markdown shows it, so that no sign in it starts a list or a style.
pub(super) fn shown(text: &str) -> String {
    let mut text = plain(text).replace('~', "\\~");
    // A number with a dot, a plus or a minus would start a list within the line
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    if text.get(digits..).is_some_and(|rest| {
        let signs: &[char] = if digits == 0 {
            &['-', '+']
        } else {
            &['.', ')']
        };
        rest.starts_with(signs)
    }) {
        text.insert(digits, '\\');
    }
    text
}

/// The text on one line.
pub(super) fn line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text as a sentence with its end.
pub(super) fn sentence(text: &str) -> String {
    let text = line(text);
    if text.ends_with(['.', '?', '!']) {
        text
    } else {
        format!("{text}.")
    }
}

/// The text as the end of a question.
pub(super) fn question(text: &str) -> String {
    format!("{}?", line(text).trim_end_matches(['.', '?', '!']))
}

/// Several words or numbers in one row, with `last` before the last one.
pub(super) fn row(words: &[String], last: &str) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., end] => format!("{} {last} {end}", first.join(", ")),
    }
}

/// The numbers of steps as a person writes them, such as "3 to 5, 7 and 9", with the word before them.
pub(super) fn spans(mut numbers: Vec<usize>) -> (&'static str, String) {
    numbers.sort_unstable();
    numbers.dedup();
    let word = if numbers.len() == 1 { "step" } else { "steps" };
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for number in numbers {
        match spans.last_mut() {
            Some((_, last)) if *last + 1 == number => *last = number,
            _ => spans.push((number, number)),
        }
    }
    let words = spans
        .into_iter()
        .flat_map(|(first, last)| match last - first {
            0 => vec![first.to_string()],
            1 => vec![first.to_string(), last.to_string()],
            _ => vec![format!("{first} to {last}")],
        });
    (word, row(&words.collect::<Vec<_>>(), "and"))
}

/// The name of a record.
pub(super) fn name(record: &Record) -> String {
    line(record.text("name"))
}

/// What a decision asks, or else its name. Of another record, its name.
pub(super) fn title(record: &Record) -> String {
    let asked = record.text("question");
    if record.kind() == "decision-point" && !asked.trim().is_empty() {
        line(asked)
    } else {
        name(record)
    }
}

/// Which record a line comes from.
pub(super) fn mark(record: &Record) -> String {
    format!("({})", record.name())
}

/// The texts of a list.
pub(super) fn texts(list: &[Value]) -> Vec<String> {
    let texts = list.iter().filter_map(Value::as_str);
    texts.map(line).filter(|text| !text.is_empty()).collect()
}

/// One value as a person writes it.
pub(super) fn value(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), line)
}

/// What an activity needs or gives, with where it comes from and what it can be.
pub(super) fn item(item: &Value) -> String {
    let label = value(&item["label"]);
    let allowed = item["allowed_values"].as_array().into_iter().flatten();
    let allowed: Vec<String> = allowed.map(value).collect();
    let from = item["source_system"].as_str();
    let mut more: Vec<String> = (from.map(|from| format!("from {}", line(from))))
        .into_iter()
        .collect();
    if !allowed.is_empty() {
        more.push(row(&allowed, "or"));
    }
    if more.is_empty() {
        label
    } else {
        format!("{label} ({})", more.join(", "))
    }
}
