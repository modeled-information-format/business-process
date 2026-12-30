//! Identifiers that XML allows, each only once in a file.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub(super) struct Ids {
    used: BTreeSet<String>,
    /// The last number that was tried for a text.
    numbers: BTreeMap<String, usize>,
}

impl Ids {
    /// An identifier for this text. It is the text itself, if XML allows it and nothing else has it.
    pub(super) fn of(&mut self, text: &str) -> String {
        self.free(&name(text))
    }

    /// The text itself, or with a number if something has it already.
    pub(super) fn free(&mut self, text: &str) -> String {
        if self.used.insert(text.to_owned()) {
            return text.to_owned();
        }
        let number = self.numbers.entry(text.to_owned()).or_insert(1);
        loop {
            *number += 1;
            let found = format!("{text}_{number}");
            if self.used.insert(found.clone()) {
                return found;
            }
        }
    }

    pub(super) fn has(&self, text: &str) -> bool {
        self.used.contains(text)
    }
}

/// The text as a name in XML. Tools do not agree on which letters beyond ASCII are allowed.
pub(super) fn name(text: &str) -> String {
    let is_first = |sign: char| sign.is_ascii_alphabetic() || sign == '_';
    let is_next = |sign: char| sign.is_ascii_alphanumeric() || matches!(sign, '_' | '-' | '.');
    let signs = text.chars();
    let signs = signs.map(|sign| if is_next(sign) { sign } else { '_' });
    let mut id: String = signs.collect();
    if !id.starts_with(is_first) {
        id.insert(0, '_');
    }
    id
}
