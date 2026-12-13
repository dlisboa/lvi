//! The inline layer of Markdown.
//!
//! The Markdown grammar has two parts. The block grammar finds headings,
//! lists and code blocks. For each paragraph and heading it makes an
//! `inline` node and does not look inside. The inline grammar reads the
//! text of those nodes: code spans, emphasis and links.
//!
//! ```text
//! block tree ──find the `inline` nodes──▶ byte ranges
//! inline parser.set_included_ranges(ranges) ──▶ inline tree
//! ```
//!
//! The inline parser reads the whole rope but sees only the included
//! ranges, so its byte offsets are those of the whole text. After each
//! change the layer parses again from nothing, because the ranges move.
//! A text over `MAX_BYTES` has no inline layer.

use ropey::Rope;
use tree_sitter::{Parser, Range, Tree};

use super::{languages::LanguageConfig, parse_rope};

/// The largest text that gets an inline layer (512 KB). Each edit parses
/// the layer again from nothing.
pub const MAX_BYTES: usize = 512 << 10;

/// The parser and the tree of the inline grammar.
pub struct Inline {
    parser: Parser,
    tree: Option<Tree>,
}

impl Inline {
    /// The inline layer of `config`, or `None` for a language with one
    /// layer.
    pub fn new(config: &LanguageConfig) -> Option<Inline> {
        let language = config.inline_language()?;
        let mut parser = Parser::new();
        parser.set_language(&language).ok()?;
        Some(Inline { parser, tree: None })
    }

    /// The inline tree. `None` before the first parse, in an empty text,
    /// and in a text that is too large.
    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    /// Parse the `inline` nodes of the block tree `block` again.
    pub fn reparse(&mut self, block: &Tree, text: &Rope) {
        let ranges = inline_ranges(block);
        self.tree = None;
        if ranges.is_empty() || text.len_bytes() > MAX_BYTES {
            return;
        }
        if self.parser.set_included_ranges(&ranges).is_ok() {
            self.tree = parse_rope(&mut self.parser, text, None);
        }
    }
}

/// The ranges of the `inline` nodes, in text order.
fn inline_ranges(block: &Tree) -> Vec<Range> {
    let mut out = Vec::new();
    let mut cursor = block.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "inline" {
            out.push(node.range());
        } else if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return out;
            }
        }
    }
}
