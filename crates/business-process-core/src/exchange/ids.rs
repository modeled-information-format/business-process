//! Identifiers that XML allows, each only once in a file.

use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub(super) struct Ids {
    used: BTreeSet<String>,
}

impl Ids {
    /// An identifier for this text. It is the text itself, if XML allows it and nothing else has it.
    pub(super) fn of(&mut self, text: &str) -> String {
        let is_first = |sign: char| sign.is_alphabetic() || sign == '_';
        let is_next = |sign: char| sign.is_alphanumeric() || matches!(sign, '_' | '-' | '.');
        let mut id: String = text
            .chars()
            .map(|sign| if is_next(sign) { sign } else { '_' })
            .collect();
        if !id.starts_with(is_first) {
            id.insert(0, '_');
        }
        let mut found = id.clone();
        let mut number = 1;
        while !self.used.insert(found.clone()) {
            number += 1;
            found = format!("{id}_{number}");
        }
        found
    }
}
