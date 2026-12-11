//! Conversions between char indices and (line, col) positions.
//!
//! A position is a char index into the rope (see `docs/rope.md`). Some
//! code needs a line and a column instead, for example the renderer and
//! the `j` and `k` motions. This module converts between the two forms.
//!
//! `col` counts chars, not bytes and not screen cells. For screen cells,
//! see `core::width`.
//!
//! In the rope, a file that ends with `\n` has one more, empty line after
//! that `\n`. Vi does not show that line, and the cursor cannot go there.
//! `last_line` gives the last line that vi shows.

use ropey::Rope;

/// A line and a column, both counted from 0. `col` counts chars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Pos {
    /// The line, counted from 0.
    pub line: usize,
    /// The column in chars, counted from 0.
    pub col: usize,
}

/// Convert a char index to a line and a column.
///
/// An index past the end of the text is clamped to the end.
pub fn char_to_pos(text: &Rope, idx: usize) -> Pos {
    let idx = idx.min(text.len_chars());
    let line = text.char_to_line(idx);
    Pos {
        line,
        col: idx - text.line_to_char(line),
    }
}

/// Convert a line and a column to a char index.
///
/// The line is clamped to `last_line`. The column is clamped to the length
/// of the line without its line ending, so the result can be the position
/// of the `\n`. Normal mode moves the cursor back by one from there.
pub fn pos_to_char(text: &Rope, pos: Pos) -> usize {
    let line = pos.line.min(last_line(text));
    text.line_to_char(line) + pos.col.min(line_len_no_eol(text, line))
}

/// The last line that vi shows, counted from 0.
///
/// A trailing `\n` does not start a new visible line. An empty text has
/// one line, line 0.
pub fn last_line(text: &Rope) -> usize {
    let lines = text.len_lines();
    let last_is_empty = text.line(lines - 1).len_chars() == 0;
    if lines > 1 && last_is_empty {
        lines - 2
    } else {
        lines - 1
    }
}

/// The number of chars in `line`, without the `\n` at its end.
pub fn line_len_no_eol(text: &Rope, line: usize) -> usize {
    let slice = text.line(line);
    let len = slice.len_chars();
    if len > 0 && slice.char(len - 1) == '\n' {
        len - 1
    } else {
        len
    }
}

/// The char index of the `\n` at the end of `line`. If the line has no
/// `\n`, this is the end of the text.
pub fn line_end_char(text: &Rope, line: usize) -> usize {
    text.line_to_char(line) + line_len_no_eol(text, line)
}

/// Clamp `pos` for normal mode: the cursor is on a char, never on a line
/// ending. On an empty line, the cursor is at the start of the line.
///
/// Motions can return the position of a line ending (see `core::motion`).
/// Normal-mode commands call this function on the result.
pub fn clamp_normal(text: &Rope, pos: usize) -> usize {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos).min(last_line(text));
    let start = text.line_to_char(line);
    let len = line_len_no_eol(text, line);
    if len == 0 {
        return start;
    }
    let end = start + len;
    if pos >= end {
        return super::grapheme::prev_grapheme(text, end);
    }
    super::grapheme::grapheme_start(text, pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ropey::Rope;

    #[test]
    fn pos_roundtrip_ascii() {
        let text = Rope::from_str("ab\ncd\nef");
        for idx in 0..text.len_chars() {
            assert_eq!(pos_to_char(&text, char_to_pos(&text, idx)), idx);
        }
        assert_eq!(char_to_pos(&text, 4), Pos { line: 1, col: 1 });
    }

    #[test]
    fn pos_to_char_clamps_past_eol() {
        let text = Rope::from_str("ab\ncd");
        assert_eq!(pos_to_char(&text, Pos { line: 0, col: 9 }), 2);
        assert_eq!(pos_to_char(&text, Pos { line: 9, col: 0 }), 3);
    }

    #[test]
    fn last_line_ignores_trailing_newline() {
        assert_eq!(last_line(&Rope::from_str("a\nb\n")), 1);
        assert_eq!(last_line(&Rope::from_str("a\nb")), 1);
        assert_eq!(last_line(&Rope::from_str("")), 0);
        assert_eq!(last_line(&Rope::from_str("\n")), 0);
        assert_eq!(last_line(&Rope::from_str("\n\n")), 1);
    }

    #[test]
    fn only_lf_is_a_line_break() {
        assert_eq!(Rope::from_str("a\rb").len_lines(), 1);
        assert_eq!(Rope::from_str("a\u{2028}b\u{85}c").len_lines(), 1);
        assert_eq!(line_len_no_eol(&Rope::from_str("a\rb\n"), 0), 3);
    }

    #[test]
    fn clamp_normal_keeps_cursor_on_a_char() {
        let text = Rope::from_str("abc\n\nx\n");
        assert_eq!(clamp_normal(&text, 1), 1);
        assert_eq!(
            clamp_normal(&text, 3),
            2,
            "the newline of line 0 goes to its last char"
        );
        assert_eq!(
            clamp_normal(&text, 4),
            4,
            "an empty line stays at its start"
        );
        assert_eq!(
            clamp_normal(&text, 7),
            5,
            "the end of the text goes to the last char"
        );
        assert_eq!(clamp_normal(&Rope::from_str(""), 5), 0);
    }

    #[test]
    fn line_len_and_end_exclude_line_ending() {
        let text = Rope::from_str("abc\nd");
        assert_eq!(line_len_no_eol(&text, 0), 3);
        assert_eq!(line_len_no_eol(&text, 1), 1);
        assert_eq!(line_end_char(&text, 0), 3);
        assert_eq!(line_end_char(&text, 1), 5);
    }
}
