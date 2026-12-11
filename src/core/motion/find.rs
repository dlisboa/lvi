//! Find motions: `f t F T`, the repeats `;` and `,`, and `%`.

use ropey::Rope;

use super::{CharSearch, MotionKind, MotionResult};
use crate::core::position::{last_line, line_end_char};

const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// `f t F T`: the `n`-th match of `search.ch` on the current line.
///
/// `skip_adjacent` is for `;` and `,` after `t` and `T`: then a match right
/// next to the cursor is skipped. Without this rule, `;` after `t` does
/// not move.
///
/// Forward searches are inclusive. Backward searches are exclusive, as in vi.
pub fn find_char(
    text: &Rope,
    pos: usize,
    search: CharSearch,
    n: usize,
    skip_adjacent: bool,
) -> Option<MotionResult> {
    let line = text.char_to_line(pos);
    let skip = usize::from(search.till && skip_adjacent);
    let till = usize::from(search.till);
    let (target, kind) = if search.forward {
        let candidates = (pos + 1 + skip)..line_end_char(text, line);
        let hit = candidates
            .filter(|&i| text.char(i) == search.ch)
            .nth(n - 1)?;
        (hit - till, MotionKind::Inclusive)
    } else {
        let start = text.line_to_char(line);
        let candidates = (start..pos.saturating_sub(skip)).rev();
        let hit = candidates
            .filter(|&i| text.char(i) == search.ch)
            .nth(n - 1)?;
        (hit + till, MotionKind::Exclusive)
    };
    Some(MotionResult {
        pos: target,
        kind,
        want_col: None,
    })
}

/// `;` (or `,` if `reverse`): repeat the last character search.
pub fn repeat_find(
    text: &Rope,
    pos: usize,
    last: CharSearch,
    reverse: bool,
    n: usize,
) -> Option<MotionResult> {
    let search = CharSearch {
        forward: last.forward != reverse,
        ..last
    };
    find_char(text, pos, search, n, true)
}

/// `%`. Without a count: find the first bracket at or after the cursor on
/// the line, then go to its match. With a count N (1 to 100): go to the
/// line at N percent of the file.
pub fn match_pair(text: &Rope, pos: usize, count: Option<usize>) -> Option<MotionResult> {
    if let Some(percent) = count {
        return percent_line(text, percent);
    }
    let line_end = line_end_char(text, text.char_to_line(pos));
    let (at, bracket) = (pos..line_end)
        .map(|i| (i, text.char(i)))
        .find(|&(_, c)| pair_of(c).is_some())?;
    let target = matching_bracket(text, at, bracket)?;
    Some(MotionResult {
        pos: target,
        kind: MotionKind::Inclusive,
        want_col: None,
    })
}

/// The position of the bracket matching the bracket directly at `pos`, or
/// `None` if `pos` is not on a bracket or has no match.
pub fn bracket_match(text: &Rope, pos: usize) -> Option<usize> {
    if pos >= text.len_chars() {
        return None;
    }
    matching_bracket(text, pos, text.char(pos))
}

/// The pair that contains `c`, as `(open, close)`.
fn pair_of(c: char) -> Option<(char, char)> {
    PAIRS
        .into_iter()
        .find(|&(open, close)| c == open || c == close)
}

/// The position of the bracket that matches the bracket at `at`. Nested
/// pairs of the same kind are skipped.
fn matching_bracket(text: &Rope, at: usize, bracket: char) -> Option<usize> {
    let (open, close) = pair_of(bracket)?;
    let mut depth = 0usize;
    if bracket == open {
        for (i, c) in text.chars_at(at).enumerate() {
            depth = step_depth(depth, c, open, close)?;
            if depth == 0 {
                return Some(at + i);
            }
        }
    } else {
        let mut chars = text.chars_at(at + 1);
        let mut i = at + 1;
        while let Some(c) = chars.prev() {
            i -= 1;
            depth = step_depth(depth, c, close, open)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Update the nesting depth for one char. `inner` opens a level in the
/// scan direction and `outer` closes one.
fn step_depth(depth: usize, c: char, inner: char, outer: char) -> Option<usize> {
    if c == inner {
        Some(depth + 1)
    } else if c == outer {
        depth.checked_sub(1)
    } else {
        Some(depth)
    }
}

/// `N%`: the first non-blank char of the line at N percent of the file.
fn percent_line(text: &Rope, percent: usize) -> Option<MotionResult> {
    if percent == 0 || percent > 100 {
        return None;
    }
    let lines = last_line(text) + 1;
    let number = (percent * lines).div_ceil(100);
    Some(super::line::goto_line(text, number))
}
