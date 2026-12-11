//! Extended grapheme cluster boundaries and widths (`unicode-segmentation`,
//! ADR 0010).
//!
//! `core` stores positions as char indices. These helpers map between char
//! indices and grapheme cluster boundaries on a line so `h`, `l`, `x` and
//! rendering treat a family emoji, flag emoji or combining accent as one unit.

use ropey::Rope;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::position::line_len_no_eol;

/// Char index of the next grapheme cluster boundary after `pos` on the same
/// line (up to `line_end`). Returns `pos` if already at or past `line_end`.
pub fn next_grapheme(text: &Rope, pos: usize) -> usize {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let line_start = text.line_to_char(line);
    let line_end = line_start + line_len_no_eol(text, line);
    if pos >= line_end {
        return line_end;
    }
    let slice = text.slice(line_start..line_end);
    let content = slice.to_string();
    let rel_chars = pos - line_start;
    let mut char_idx = 0;
    for g in content.graphemes(true) {
        let len = g.chars().count();
        if char_idx + len > rel_chars {
            return line_start + char_idx + len;
        }
        char_idx += len;
    }
    line_end
}

/// Char index of the previous grapheme cluster start before `pos` on the same
/// line. Returns `line_start` if already at or before `line_start`.
pub fn prev_grapheme(text: &Rope, pos: usize) -> usize {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let line_start = text.line_to_char(line);
    if pos <= line_start {
        return line_start;
    }
    let line_end = line_start + line_len_no_eol(text, line);
    let rel_chars = pos.min(line_end) - line_start;
    let content = text.slice(line_start..line_end).to_string();
    let mut char_idx = 0;
    let mut prev = 0;
    for g in content.graphemes(true) {
        let len = g.chars().count();
        if char_idx >= rel_chars {
            break;
        }
        prev = char_idx;
        char_idx += len;
    }
    line_start + prev
}

/// Char index of the start of the grapheme cluster containing `pos` on its line.
pub fn grapheme_start(text: &Rope, pos: usize) -> usize {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let line_start = text.line_to_char(line);
    let line_end = line_start + line_len_no_eol(text, line);
    if pos <= line_start || pos >= line_end {
        return pos.min(line_end);
    }
    let rel_chars = pos - line_start;
    let content = text.slice(line_start..line_end).to_string();
    let mut char_idx = 0;
    for g in content.graphemes(true) {
        let len = g.chars().count();
        if char_idx + len > rel_chars {
            return line_start + char_idx;
        }
        char_idx += len;
    }
    line_start
}

/// Display width of a single grapheme cluster `g` starting at `at_col`.
pub fn grapheme_width(g: &str, tab_width: usize, at_col: usize) -> usize {
    let mut chars = g.chars();
    let Some(first) = chars.next() else {
        return 0;
    };
    if chars.next().is_none() {
        if first == '\t' {
            let tab_width = tab_width.max(1);
            return tab_width - at_col % tab_width;
        }
        if first.is_control() {
            return 2;
        }
        return first.width().unwrap_or(0);
    }
    // Multi-codepoint cluster: ZWJ sequences and flag regional indicators render
    // as a 2-cell emoji in modern terminals; combining marks keep the base width.
    if g.contains('\u{200d}') || is_regional_indicator(first) {
        return 2;
    }
    g.width().min(2)
}

fn is_regional_indicator(c: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grapheme_boundaries_ascii_combining_and_emoji() {
        let text = Rope::from_str("e\u{0301}👨‍👩‍👧‍👦🇧🇷a\n");
        assert_eq!(next_grapheme(&text, 0), 2);
        assert_eq!(next_grapheme(&text, 2), 9);
        assert_eq!(next_grapheme(&text, 9), 11);
        assert_eq!(next_grapheme(&text, 11), 12);
        assert_eq!(prev_grapheme(&text, 12), 11);
        assert_eq!(prev_grapheme(&text, 11), 9);
        assert_eq!(prev_grapheme(&text, 9), 2);
        assert_eq!(prev_grapheme(&text, 2), 0);
        assert_eq!(grapheme_width("e\u{0301}", 4, 0), 1);
        assert_eq!(grapheme_width("👨‍👩‍👧‍👦", 4, 0), 2);
        assert_eq!(grapheme_width("🇧🇷", 4, 0), 2);
    }
}
