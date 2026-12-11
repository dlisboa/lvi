//! Line motions: `h l j k 0 ^ $ G gg`.

use ropey::Rope;

use super::{MotionKind, MotionResult};
use crate::core::cursor::Cursor;
use crate::core::position::{clamp_normal, last_line, line_end_char, line_len_no_eol};
use crate::core::width::{char_col_at_display, display_col};

/// `h`: move left by up to `n` chars. Never leave the line.
pub fn left(text: &Rope, pos: usize, n: usize) -> Option<usize> {
    let col = pos - line_start(text, pos);
    (col > 0).then(|| pos - n.min(col))
}

/// `l`: move right by up to `n` chars. The result can be the position of
/// the line ending, so that `dl` at the last char works.
pub fn right(text: &Rope, pos: usize, n: usize) -> Option<usize> {
    let line = text.char_to_line(pos);
    let start = text.line_to_char(line);
    let len = line_len_no_eol(text, line);
    let col = pos - start;
    (col < len).then(|| start + (col + n).min(len))
}

/// `j` (`down`) or `k`: move `n` lines and keep the display column.
///
/// The display column comes from `cursor.want_col`, or from the current
/// position if `want_col` is `None`. The result stores it as `want_col`,
/// so that a short line on the way does not lose it.
pub fn vertical(
    text: &Rope,
    cursor: &Cursor,
    n: usize,
    down: bool,
    tab: usize,
) -> Option<MotionResult> {
    let pos = cursor.pos.min(text.len_chars());
    let line = text.char_to_line(pos).min(last_line(text));
    let target = if down {
        line.saturating_add(n).min(last_line(text))
    } else {
        line.saturating_sub(n)
    };
    if target == line {
        return None;
    }
    let want = cursor
        .want_col
        .unwrap_or_else(|| display_col(text, line, pos - text.line_to_char(line), tab));
    let col = char_col_at_display(text, target, want, tab);
    Some(MotionResult {
        pos: clamp_normal(text, text.line_to_char(target) + col),
        kind: MotionKind::Linewise,
        want_col: Some(want),
    })
}

/// `0`: the first char of the line.
pub fn line_start(text: &Rope, pos: usize) -> usize {
    text.line_to_char(text.char_to_line(pos))
}

/// `^`: the first char of the line that is not a space or a tab. On a line
/// with only blanks, the last char.
pub fn first_non_blank_of(text: &Rope, pos: usize) -> usize {
    first_non_blank(text, text.char_to_line(pos))
}

/// The first non-blank char of `line`. See `first_non_blank_of`.
pub fn first_non_blank(text: &Rope, line: usize) -> usize {
    let start = text.line_to_char(line);
    let len = line_len_no_eol(text, line);
    let offset = text
        .line(line)
        .chars()
        .take(len)
        .position(|c| c != ' ' && c != '\t');
    clamp_normal(text, start + offset.unwrap_or(len))
}

/// `$`: the last char of the line `n - 1` lines below. Sets `want_col` to
/// `usize::MAX`, so that `j` and `k` then go to the end of each line.
pub fn line_end(text: &Rope, pos: usize, n: usize) -> MotionResult {
    let line = text
        .char_to_line(pos)
        .saturating_add(n - 1)
        .min(last_line(text));
    MotionResult {
        pos: clamp_normal(text, line_end_char(text, line)),
        kind: MotionKind::Inclusive,
        want_col: Some(usize::MAX),
    }
}

/// `G` and `gg`: the first non-blank char of line `number` (counted from
/// 1). A number past the end gives the last line.
pub fn goto_line(text: &Rope, number: usize) -> MotionResult {
    let line = number.saturating_sub(1).min(last_line(text));
    MotionResult {
        pos: first_non_blank(text, line),
        kind: MotionKind::Linewise,
        want_col: None,
    }
}
