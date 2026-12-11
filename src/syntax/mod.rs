//! Syntax trees with tree-sitter, for highlighting (and in Task 3.3, for
//! syntax text objects).
//!
//! ```text
//! Document::open ──▶ Syntax::parse(text, language id)
//! Document::apply(cs) ──▶ Syntax::update(cs, old, new): InputEdits, then an incremental reparse
//! editor_view ──▶ Syntax::highlights(text, visible lines) ──▶ Theme::get(scope)
//! ```
//!
//! Positions in lvi are char indices; tree-sitter uses bytes. `update`
//! converts each edit of the changeset with the old and new rope. The
//! parser reads the rope chunk by chunk, so no `String` copy is made.
//!
//! Parsing runs on the main thread. A file over `MAX_BYTES` gets no
//! syntax tree.

pub mod languages;
pub mod objects;

use std::ops::Range;

use ropey::Rope;
use tree_sitter::{InputEdit, Parser, Point, QueryCursor, StreamingIterator, Tree};

use crate::core::changeset::{ChangeSet, Op};
use languages::{LanguageConfig, for_id};

/// The largest file that gets a syntax tree (5 MB).
pub const MAX_BYTES: usize = 5 << 20;

/// The syntax tree of one document.
pub struct Syntax {
    config: &'static LanguageConfig,
    parser: Parser,
    tree: Tree,
}

impl std::fmt::Debug for Syntax {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Syntax")
            .field("language", &self.config.ids)
            .finish_non_exhaustive()
    }
}

/// One highlighted span, in chars. `capture` names the scope (`scope`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Highlight {
    /// The first char.
    pub start: usize,
    /// The char after the last one.
    pub end: usize,
    /// The capture index in the query.
    pub capture: u32,
}

impl Syntax {
    /// Parse `text` as the language with LSP id `language`. `None` for a
    /// language without a grammar, or a text over `MAX_BYTES`.
    pub fn parse(text: &Rope, language: &str) -> Option<Syntax> {
        if text.len_bytes() > MAX_BYTES {
            return None;
        }
        let config = for_id(language)?;
        config.query()?;
        let mut parser = Parser::new();
        parser.set_language(&config.language).ok()?;
        let tree = parse_rope(&mut parser, text, None)?;
        Some(Syntax {
            config,
            parser,
            tree,
        })
    }

    /// Apply `cs` (which changed `old` into `new`) to the tree, and parse
    /// again from the old tree.
    pub fn update(&mut self, cs: &ChangeSet, old: &Rope, new: &Rope) {
        for edit in input_edits(cs, old) {
            self.tree.edit(&edit);
        }
        self.reparse(new, true);
    }

    /// Parse `text` again: from the old tree if `incremental`, else from
    /// nothing (after undo and redo, which have no single changeset).
    pub fn reparse(&mut self, text: &Rope, incremental: bool) {
        let old = incremental.then_some(&self.tree);
        if let Some(tree) = parse_rope(&mut self.parser, text, old) {
            self.tree = tree;
        }
    }

    /// The highlights on `lines`, in paint order: wider spans first, so that
    /// an inner span (an escape in a string) is painted over its parent;
    /// for the same span, the earlier pattern of the query last, because it
    /// wins.
    pub fn highlights(&self, text: &Rope, lines: Range<usize>) -> Vec<Highlight> {
        let last = text.len_lines();
        let start = text.line_to_byte(lines.start.min(last));
        let end = text.line_to_byte(lines.end.min(last));
        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(start..end);
        let provider = |node: tree_sitter::Node| {
            text.byte_slice(node.byte_range())
                .chunks()
                .map(str::as_bytes)
        };
        let Some(query) = self.config.query() else {
            return Vec::new();
        };
        let mut matches = cursor.matches(query, self.tree.root_node(), provider);
        let mut out = Vec::new();
        while let Some(m) = matches.next() {
            for c in m.captures() {
                let range = c.node.byte_range();
                let span = (text.byte_to_char(range.start), text.byte_to_char(range.end));
                out.push((span, m.pattern_index, c.index));
            }
        }
        out.sort_by_key(|&((s, e), pattern, _)| {
            (std::cmp::Reverse(e - s), std::cmp::Reverse(pattern))
        });
        out.into_iter()
            .map(|((start, end), _, capture)| Highlight {
                start,
                end,
                capture,
            })
            .collect()
    }

    /// The scope name of a capture: `keyword`, `function.method`.
    pub fn scope(&self, capture: u32) -> &'static str {
        let names = self.config.query().map_or(&[][..], |q| q.capture_names());
        usize::try_from(capture)
            .ok()
            .and_then(|i| names.get(i).copied())
            .unwrap_or("")
    }

    /// The tree as an S-expression, for tests.
    pub fn sexp(&self) -> String {
        self.tree.root_node().to_sexp()
    }

    /// The tree.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }
}

/// Parse `text`, reading it chunk by chunk.
fn parse_rope(parser: &mut Parser, text: &Rope, old: Option<&Tree>) -> Option<Tree> {
    let mut read = |byte: usize, _: Point| -> &[u8] {
        if byte >= text.len_bytes() {
            return &[];
        }
        let (chunk, start, _, _) = text.chunk_at_byte(byte);
        &chunk.as_bytes()[byte - start..]
    };
    parser.parse_with_options(&mut read, old, None)
}

/// The tree-sitter edits of `cs`, from the end of the text to the start.
/// The tree applies the edits one after the other, so each edit is in
/// the text as it is then: positions before it are still those of `old`,
/// and its new end is its start plus the inserted text.
fn input_edits(cs: &ChangeSet, old: &Rope) -> Vec<InputEdit> {
    let mut at = 0;
    let mut spans: Vec<(usize, usize, String)> = Vec::new();
    for op in cs.ops() {
        let (end, text) = match op {
            Op::Retain(n) => {
                at += n;
                continue;
            }
            Op::Delete(n) => (at + n, ""),
            Op::Insert(s) => (at, s.as_str()),
        };
        match spans.last_mut() {
            Some(last) if last.1 == at => {
                last.1 = end;
                last.2.push_str(text);
            }
            _ => spans.push((at, end, text.to_string())),
        }
        at = end;
    }
    spans
        .into_iter()
        .rev()
        .map(|(start, end, text)| input_edit(old, start, end, &text))
        .collect()
}

/// The edit that replaces chars `start..end` of `old` with `text`.
fn input_edit(old: &Rope, start: usize, end: usize, text: &str) -> InputEdit {
    let point = |c: usize| {
        let line = old.char_to_line(c);
        Point {
            row: line,
            column: old.char_to_byte(c) - old.line_to_byte(line),
        }
    };
    let start_position = point(start);
    let new_end_position = match text.rfind('\n') {
        Some(i) => Point {
            row: start_position.row + text.matches('\n').count(),
            column: text.len() - i - 1,
        },
        None => Point {
            row: start_position.row,
            column: start_position.column + text.len(),
        },
    };
    let start_byte = old.char_to_byte(start);
    InputEdit {
        start_byte,
        old_end_byte: old.char_to_byte(end),
        new_end_byte: start_byte + text.len(),
        start_position,
        old_end_position: point(end),
        new_end_position,
    }
}
