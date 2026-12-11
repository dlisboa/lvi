//! Widen a selection to the next larger text object (`<A-o>`).
//!
//! A `SelectionLadder` gives, for a range, the next larger range.
//! `TextObjectLadder` collects the text objects at the start of the range
//! and picks the **smallest one that strictly contains** the range:
//!
//! ```text
//! f("a|bc d")
//!     abc          iw
//!     abc␠         aw
//!     abc d        i"
//!    "abc d"       a"   (i( is the same range, so it is skipped)
//!   ("abc d")      a(
//! f("abc d")       ip, then the whole file
//! ```
//!
//! Phase 3 adds a ladder over tree-sitter nodes.

use ropey::Rope;

use crate::core::textobject::{TextObject, select};

/// The deepest nesting of pairs and tags that the ladder looks at.
const MAX_DEPTH: usize = 64;

/// A source of larger ranges. Ranges are `(start, end)`, end exclusive.
pub trait SelectionLadder {
    /// The next range that strictly contains `range`, or `None` at the top.
    fn expand(&self, text: &Rope, range: (usize, usize)) -> Option<(usize, usize)>;
}

/// The ladder over words, quotes, pairs, tags, paragraphs and the file.
#[derive(Debug, Default, Clone, Copy)]
pub struct TextObjectLadder;

impl SelectionLadder for TextObjectLadder {
    fn expand(&self, text: &Rope, range: (usize, usize)) -> Option<(usize, usize)> {
        candidates(text, range.0)
            .into_iter()
            .filter(|&c| strictly_contains(c, range))
            .min_by_key(|&(start, end)| end - start)
    }
}

/// True if `outer` holds all of `inner` and is longer.
fn strictly_contains(outer: (usize, usize), inner: (usize, usize)) -> bool {
    outer.0 <= inner.0 && outer.1 >= inner.1 && outer.1 - outer.0 > inner.1 - inner.0
}

/// All text objects at `pos`, inner and around, at each nesting depth.
fn candidates(text: &Rope, pos: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut add = |obj: TextObject, count: usize| {
        let mut found = false;
        for inner in [true, false] {
            if let Some(r) = select(text, pos, obj, inner, count) {
                out.push((r.start, r.end));
                found = true;
            }
        }
        found
    };
    add(TextObject::Word { big: false }, 1);
    for q in ['"', '\'', '`'] {
        add(TextObject::Quote(q), 1);
    }
    let pairs = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
    let nested = pairs.map(|(open, close)| TextObject::Pair { open, close });
    for obj in nested.into_iter().chain([TextObject::Tag]) {
        (1..=MAX_DEPTH).take_while(|&n| add(obj, n)).for_each(drop);
    }
    add(TextObject::Paragraph, 1);
    out.push((0, text.len_chars()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(text: &str, pos: usize, n: usize) -> Vec<String> {
        let rope = Rope::from_str(text);
        let mut range = (pos, pos);
        let mut out = Vec::new();
        for _ in 0..n {
            let Some(next) = TextObjectLadder.expand(&rope, range) else {
                break;
            };
            out.push(rope.slice(next.0..next.1).to_string());
            range = next;
        }
        out
    }

    #[test]
    fn word_quotes_parens_file() {
        assert_eq!(
            steps("f(\"abc d\")", 4, 9),
            [
                "abc",
                "abc ",
                "abc d",
                "\"abc d\"",
                "(\"abc d\")",
                "f(\"abc d\")"
            ]
        );
    }

    #[test]
    fn nested_pairs_go_outward() {
        assert_eq!(steps("((a))", 2, 9), ["a", "(a)", "((a))"]);
    }
}
