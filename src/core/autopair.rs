//! Auto pairs: what typing a bracket or a quote does in insert mode.
//!
//! ```text
//! typed  before        after         rule
//! (      foo|          foo(|)        open the pair
//! )      foo(a|)       foo(a)|       jump after the closing char
//! )      foo(a| b)     foo(a b)|     jump over the text, too
//! "      foo|          foo"|"        quote: pair
//! "      foo"bar|"     foo"bar"|     quote inside a string: jump
//! '      don|          don'|         apostrophe after a word: plain
//! ```
//!
//! Only the line of the cursor counts. An opening char makes a pair only
//! if the next char is the end of the line, a blank or a closing bracket,
//! so `(` before a word stays a single `(`. A closing char jumps only if
//! an unmatched opening char is before the cursor on the line, and an
//! unmatched closing char is after it.

use ropey::Rope;

use super::position::line_len_no_eol;

/// What a typed char does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Insert the char only.
    Plain,
    /// Insert the char and this closing char after it; the cursor stays
    /// between them.
    Pair(char),
    /// Insert nothing; move the cursor this many chars right.
    Jump(usize),
}

/// The closing char of an opening bracket.
fn closer(open: char) -> Option<char> {
    Some(match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return None,
    })
}

/// The opening char of a closing bracket.
fn opener(close: char) -> Option<char> {
    Some(match close {
        ')' => '(',
        ']' => '[',
        '}' => '{',
        _ => return None,
    })
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '`')
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The chars of the line of `pos` before the cursor, and the ones after.
fn split_line(text: &Rope, pos: usize) -> (Vec<char>, Vec<char>) {
    let pos = pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let start = text.line_to_char(line);
    let end = start + line_len_no_eol(text, line);
    let at = pos.min(end);
    (
        text.slice(start..at).chars().collect(),
        text.slice(at..end).chars().collect(),
    )
}

/// True if `next` (the char after the cursor) lets an opening char make a
/// pair: the end of the line, a blank or a closing bracket.
fn pair_allowed(next: Option<&char>) -> bool {
    next.is_none_or(|&c| c.is_whitespace() || opener(c).is_some())
}

/// What typing `c` at `pos` does.
pub fn decide(text: &Rope, pos: usize, c: char) -> Act {
    let (before, after) = split_line(text, pos);
    if let Some(open) = opener(c) {
        return jump_closer(&before, &after, open, c);
    }
    if let Some(close) = closer(c) {
        return if pair_allowed(after.first()) {
            Act::Pair(close)
        } else {
            Act::Plain
        };
    }
    if is_quote(c) {
        return quote(&before, &after, c);
    }
    Act::Plain
}

/// `c` closes `open`: jump if the pair is open on this line.
fn jump_closer(before: &[char], after: &[char], open: char, c: char) -> Act {
    let mut depth = 0usize;
    let opened = before.iter().rev().any(|&b| {
        if b == c {
            depth += 1;
            false
        } else if b == open {
            if depth == 0 {
                return true;
            }
            depth -= 1;
            false
        } else {
            false
        }
    });
    if !opened {
        return Act::Plain;
    }
    depth = 0;
    for (i, &a) in after.iter().enumerate() {
        if a == open {
            depth += 1;
        } else if a == c {
            if depth == 0 {
                return Act::Jump(i + 1);
            }
            depth -= 1;
        }
    }
    Act::Plain
}

/// The number of unescaped `q` in `chars`.
fn count_quotes(chars: &[char], q: char) -> usize {
    chars
        .iter()
        .enumerate()
        .filter(|&(i, &c)| c == q && (i == 0 || chars[i - 1] != '\\'))
        .count()
}

fn quote(before: &[char], after: &[char], q: char) -> Act {
    let inside = count_quotes(before, q) % 2 == 1;
    if inside && let Some(i) = after.iter().position(|&a| a == q) {
        return Act::Jump(i + 1);
    }
    let prev = before.last().copied();
    // A `'` after a word is an apostrophe; after `<` or `&` it starts a
    // Rust lifetime.
    let apostrophe = q == '\'' && (prev.is_some_and(is_word) || matches!(prev, Some('<' | '&')));
    if apostrophe || prev == Some(q) || !pair_allowed(after.first()) {
        return Act::Plain;
    }
    Act::Pair(q)
}

/// True if the cursor is between an empty pair, `(|)` or `"|"`: the
/// chars before and after the cursor match. `<BS>` deletes both.
pub fn between_pair(text: &Rope, pos: usize) -> bool {
    let (before, after) = split_line(text, pos);
    match (before.last(), after.first()) {
        (Some(&o), Some(&c)) => closer(o) == Some(c) || (is_quote(o) && o == c),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` has `|` at the cursor.
    fn act(text: &str, c: char) -> Act {
        let pos = text.chars().position(|x| x == '|').expect("a cursor");
        decide(&Rope::from_str(&text.replace('|', "")), pos, c)
    }

    #[test]
    fn opening_chars_make_pairs() {
        assert_eq!(act("foo|", '('), Act::Pair(')'));
        assert_eq!(act("foo|", '['), Act::Pair(']'));
        assert_eq!(act("foo|", '{'), Act::Pair('}'));
        assert_eq!(act("foo|", '"'), Act::Pair('"'));
        assert_eq!(act("foo |", '\''), Act::Pair('\''));
        assert_eq!(act("(|)", '('), Act::Pair(')'));
        assert_eq!(act("|", '('), Act::Pair(')'));
    }

    #[test]
    fn no_pair_before_a_word() {
        assert_eq!(act("|foo", '('), Act::Plain);
        assert_eq!(act("|foo", '"'), Act::Plain);
    }

    #[test]
    fn closing_char_jumps_over_the_text() {
        assert_eq!(act("foo(|)", ')'), Act::Jump(1));
        assert_eq!(act("foo(a| b)", ')'), Act::Jump(3));
        assert_eq!(act("f(a, g(b|), c)", ')'), Act::Jump(1));
        assert_eq!(act("f(a, g(b)|, c)", ')'), Act::Jump(4));
    }

    #[test]
    fn closing_char_without_an_open_pair_is_plain() {
        assert_eq!(act("a|)", ')'), Act::Plain);
        assert_eq!(act("(a)|", ')'), Act::Plain);
        assert_eq!(act("(a|", ')'), Act::Plain);
    }

    #[test]
    fn quote_inside_a_string_jumps() {
        assert_eq!(act("foo\"bar| test\"", '"'), Act::Jump(6));
        assert_eq!(act("foo\"|\"", '"'), Act::Jump(1));
        assert_eq!(act("x = 'ab|'", '\''), Act::Jump(1));
    }

    #[test]
    fn apostrophes_and_lifetimes_are_plain() {
        assert_eq!(act("don|", '\''), Act::Plain);
        assert_eq!(act("fn f<|", '\''), Act::Plain);
        assert_eq!(act("x: &|", '\''), Act::Plain);
        assert_eq!(act("\"\"|", '"'), Act::Plain);
    }

    #[test]
    fn backspace_between_a_pair() {
        let at = |s: &str| {
            let pos = s.chars().position(|x| x == '|').expect("a cursor");
            between_pair(&Rope::from_str(&s.replace('|', "")), pos)
        };
        assert!(at("(|)") && at("a\"|\"") && at("[|]"));
        assert!(!at("(|x)") && !at("(|") && !at("|)"));
    }
}
