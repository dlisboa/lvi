//! Literal search: find a needle in the rope, line by line.
//!
//! Phase 1 searches for literal text, case-sensitive, inside one line.
//! Phase 2 replaces it with regular expressions and smartcase.
//!
//! `find` returns the first match after (or before) a position, and wraps
//! around the end of the text if `wrap` is true. The result tells the
//! caller if it wrapped, for the "search hit BOTTOM" message.

use ropey::Rope;

/// One match, as char indices, and whether the search wrapped to find it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// The first char of the match.
    pub start: usize,
    /// The char after the match.
    pub end: usize,
    /// True if the search went past the end (or start) of the text.
    pub wrapped: bool,
}

/// The matches of `needle` in `line`, as absolute `(start, end)` char
/// indices, in order. Matches do not overlap.
pub fn matches_in_line(text: &Rope, line: usize, needle: &str) -> Vec<(usize, usize)> {
    if needle.is_empty() || line >= text.len_lines() {
        return Vec::new();
    }
    let line_start = text.line_to_char(line);
    let content = text.line(line).to_string();
    let needle_len = needle.chars().count();
    content
        .match_indices(needle)
        .map(|(byte, _)| {
            let start = line_start + content[..byte].chars().count();
            (start, start + needle_len)
        })
        .collect()
}

/// The first match of `needle` after `from` (`forward`) or before it.
/// With `wrap`, continue from the other end of the text.
pub fn find(text: &Rope, needle: &str, from: usize, forward: bool, wrap: bool) -> Option<Match> {
    let from = from.min(text.len_chars());
    let here = text.char_to_line(from);
    let lines = text.len_lines();
    if forward {
        let ahead = (here..lines).find_map(|l| first_where(text, l, needle, |s| s > from));
        let around = || (0..=here).find_map(|l| first_where(text, l, needle, |s| s <= from));
        ahead
            .map(|m| hit(m, false))
            .or_else(|| wrap.then(around).flatten().map(|m| hit(m, true)))
    } else {
        let behind = (0..=here)
            .rev()
            .find_map(|l| last_where(text, l, needle, |s| s < from));
        let around = || {
            (here..lines)
                .rev()
                .find_map(|l| last_where(text, l, needle, |s| s >= from))
        };
        behind
            .map(|m| hit(m, false))
            .or_else(|| wrap.then(around).flatten().map(|m| hit(m, true)))
    }
}

fn first_where(
    text: &Rope,
    line: usize,
    needle: &str,
    ok: impl Fn(usize) -> bool,
) -> Option<(usize, usize)> {
    matches_in_line(text, line, needle)
        .into_iter()
        .find(|&(s, _)| ok(s))
}

fn last_where(
    text: &Rope,
    line: usize,
    needle: &str,
    ok: impl Fn(usize) -> bool,
) -> Option<(usize, usize)> {
    matches_in_line(text, line, needle)
        .into_iter()
        .rev()
        .find(|&(s, _)| ok(s))
}

fn hit((start, end): (usize, usize), wrapped: bool) -> Match {
    Match {
        start,
        end,
        wrapped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_in_line_uses_char_indices() {
        let text = Rope::from_str("日x日x\nx");
        assert_eq!(matches_in_line(&text, 0, "x"), vec![(1, 2), (3, 4)]);
        assert_eq!(matches_in_line(&text, 1, "x"), vec![(5, 6)]);
        assert_eq!(matches_in_line(&text, 0, ""), vec![]);
    }

    #[test]
    fn find_forward_backward_and_wrap() {
        let text = Rope::from_str("ab ab\nab");
        assert_eq!(
            find(&text, "ab", 0, true, false),
            Some(Match {
                start: 3,
                end: 5,
                wrapped: false
            })
        );
        assert_eq!(find(&text, "ab", 6, true, false), None);
        assert_eq!(
            find(&text, "ab", 6, true, true).map(|m| (m.start, m.wrapped)),
            Some((0, true))
        );
        assert_eq!(find(&text, "ab", 3, false, false).map(|m| m.start), Some(0));
        assert_eq!(
            find(&text, "ab", 0, false, true).map(|m| (m.start, m.wrapped)),
            Some((6, true))
        );
        assert_eq!(find(&text, "zz", 0, true, true), None);
    }

    #[test]
    fn find_on_empty_text() {
        assert_eq!(find(&Rope::new(), "a", 0, true, true), None);
    }
}
