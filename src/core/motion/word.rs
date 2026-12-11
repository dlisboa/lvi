//! Word motions: `w b e` and the big-word forms `W B E`.
//!
//! A small word is a run of `Word` chars or a run of `Punct` chars. A big
//! word is a run of chars that are not blank (see `core::chars`). As in
//! vi, an empty line counts as a word for `w` and `b`, but not for `e`.
//!
//! "The end" of the text is the position after the last char of the last
//! visible line (`doc_end`). A final `\n` is after the end.

use ropey::Rope;

use crate::core::chars::{CharClass, char_class};
use crate::core::position::{last_line, line_end_char};

/// `w`: the start of the next word. If there is no next word, the end of
/// the text, so that `dw` on the last word deletes it. `None` if the
/// cursor is already at the end.
pub fn start(text: &Rope, pos: usize, big: bool) -> Option<usize> {
    let end = doc_end(text);
    if pos >= end {
        return None;
    }
    let mut p = skip_class(text, pos, end, big);
    loop {
        if p >= end {
            return Some(end);
        }
        match text.char(p) {
            '\n' if p + 1 < text.len_chars() && text.char(p + 1) == '\n' => return Some(p + 1),
            c if is_blank(c) => p += 1,
            _ => return Some(p),
        }
    }
}

/// `e`: the last char of the next word end. The cursor always moves by at
/// least one char. Blank chars and empty lines are skipped.
pub fn end(text: &Rope, pos: usize, big: bool) -> Option<usize> {
    let end = doc_end(text);
    let mut p = pos + 1;
    while p < end && is_blank(text.char(p)) {
        p += 1;
    }
    if p >= end {
        return None;
    }
    let class = char_class(text.char(p), big);
    while p + 1 < end && char_class(text.char(p + 1), big) == class {
        p += 1;
    }
    Some(p)
}

/// `b`: the start of the previous word, or the previous empty line.
pub fn back(text: &Rope, pos: usize, big: bool) -> Option<usize> {
    if pos == 0 {
        return None;
    }
    let mut p = pos.min(text.len_chars()) - 1;
    loop {
        let c = text.char(p);
        if c == '\n' && (p == 0 || text.char(p - 1) == '\n') {
            return Some(p);
        }
        if !is_blank(c) {
            break;
        }
        if p == 0 {
            return Some(0);
        }
        p -= 1;
    }
    let class = char_class(text.char(p), big);
    while p > 0 && char_class(text.char(p - 1), big) == class {
        p -= 1;
    }
    Some(p)
}

/// `ge`: the last char of the previous word. Empty lines count as words.
pub fn end_back(text: &Rope, pos: usize, big: bool) -> Option<usize> {
    let pos = pos.min(text.len_chars());
    if pos == 0 {
        return None;
    }
    let mut p = pos;
    let class = text.get_char(p).map(|c| char_class(c, big));
    if matches!(class, Some(CharClass::Word | CharClass::Punct)) {
        while p > 0 && text.get_char(p - 1).map(|c| char_class(c, big)) == class {
            p -= 1;
        }
    }
    if p == 0 {
        return None;
    }
    p -= 1;
    while p > 0 && is_blank(text.char(p)) && !(text.char(p) == '\n' && text.char(p - 1) == '\n') {
        p -= 1;
    }
    Some(p)
}

/// If `pos` is on a word or punctuation char, skip the run of chars of
/// that class. Return the first position after the run.
fn skip_class(text: &Rope, pos: usize, end: usize, big: bool) -> usize {
    let class = char_class(text.char(pos), big);
    if !matches!(class, CharClass::Word | CharClass::Punct) {
        return pos;
    }
    let mut p = pos;
    while p < end && char_class(text.char(p), big) == class {
        p += 1;
    }
    p
}

/// True for spaces, tabs and line endings.
fn is_blank(c: char) -> bool {
    matches!(char_class(c, false), CharClass::Space | CharClass::Eol)
}

/// The position after the last char of the last visible line.
fn doc_end(text: &Rope) -> usize {
    line_end_char(text, last_line(text))
}
