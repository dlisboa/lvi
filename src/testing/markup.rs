//! Cursor markup for tests: `|` marks each cursor in a string.
//!
//! The char after `|` is under the cursor. `"hel|lo"` is the text
//! `"hello"` with a cursor on the second `l` (char index 3). A `|` at the
//! end of a line or of the text marks the position of the line ending or
//! of the end of the text.
//!
//! Do not use a literal `|` in test text. Construct the text and cursors
//! directly for such a test.

/// Remove the `|` markers from `s`. Return the text and the char index of
/// each marker, in order.
pub fn parse(s: &str) -> (String, Vec<usize>) {
    let mut text = String::with_capacity(s.len());
    let mut cursors = Vec::new();
    let mut chars = 0;
    for c in s.chars() {
        if c == '|' {
            cursors.push(chars);
        } else {
            text.push(c);
            chars += 1;
        }
    }
    (text, cursors)
}

/// Insert a `|` into `text` before each char index in `cursors`.
pub fn render(text: &str, cursors: &[usize]) -> String {
    let mut sorted = cursors.to_vec();
    sorted.sort_unstable();
    let mut out = String::with_capacity(text.len() + sorted.len());
    let mut next = sorted.iter().peekable();
    for (i, c) in text.chars().chain(std::iter::once('\0')).enumerate() {
        while next.peek().is_some_and(|&&pos| pos == i) {
            out.push('|');
            next.next();
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_render_roundtrip() {
        for s in ["hel|lo", "|a|b", "abc|", "foo\n|\nbar", "|"] {
            let (text, cursors) = parse(s);
            assert_eq!(render(&text, &cursors), s);
        }
        assert_eq!(parse("日|本"), ("日本".to_string(), vec![1]));
    }
}
