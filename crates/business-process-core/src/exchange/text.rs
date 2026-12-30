//! How much room a text needs in a drawing.

/// How wide a letter is about, and how high a line, in the letters that BPMN tools use.
pub(super) const LETTER: usize = 6;
pub(super) const LINE: usize = 14;

/// In how many lines the text fits into this width. A longer word is broken.
pub(super) fn lines(text: &str, width: usize) -> usize {
    let most = (width / LETTER).max(1);
    let mut lines = 0;
    let mut left = 0;
    for word in text.split_whitespace() {
        let length = word.chars().count();
        if length < left {
            left -= length + 1;
        } else {
            lines += length.div_ceil(most).max(1);
            left = (most - length % most) % most;
        }
    }
    lines
}

/// How high the text is in this width.
pub(super) fn height(text: &str, width: usize) -> usize {
    lines(text, width) * LINE
}
