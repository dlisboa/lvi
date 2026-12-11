//! Indent changes for `>`, `<` and `=`.
//!
//! The indent unit is `tab_width` spaces (with `expand_tab`) or one tab.
//! `<` removes up to one unit: a tab, or up to `tab_width` spaces. `=`
//! gives each line the indent of the first non-blank line above the
//! range. Empty lines never get an indent.

use ropey::Rope;

use crate::core::changeset::Edit;
use crate::core::position::line_len_no_eol;

/// The three indent changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentOp {
    /// `>`
    Indent,
    /// `<`
    Dedent,
    /// `=`
    Reindent,
}

/// The text of one indent level.
pub fn indent_unit(expand_tab: bool, tab_width: usize) -> String {
    if expand_tab {
        " ".repeat(tab_width.max(1))
    } else {
        "\t".to_string()
    }
}

/// The leading blanks of `line`.
pub fn leading_blanks(text: &Rope, line: usize) -> String {
    text.line(line)
        .chars()
        .take_while(|&c| c == ' ' || c == '\t')
        .collect()
}

/// The indent of the first non-blank line above `line`, or empty.
pub fn previous_indent(text: &Rope, line: usize) -> String {
    (0..line)
        .rev()
        .find(|&l| line_len_no_eol(text, l) > 0)
        .map_or_else(String::new, |l| leading_blanks(text, l))
}

/// The edit that changes the indent of `line` for `op`, if any.
/// `target` is the indent for `=`.
pub fn indent_edit(
    text: &Rope,
    line: usize,
    op: IndentOp,
    unit: &str,
    tab: usize,
    target: &str,
) -> Option<Edit> {
    if line_len_no_eol(text, line) == 0 {
        return None;
    }
    let start = text.line_to_char(line);
    let current = leading_blanks(text, line);
    match op {
        IndentOp::Indent => Some(Edit {
            start,
            end: start,
            text: Some(unit.to_string()),
        }),
        IndentOp::Dedent => {
            let remove = dedent_width(&current, tab);
            (remove > 0).then_some(Edit {
                start,
                end: start + remove,
                text: None,
            })
        }
        IndentOp::Reindent => (current != target).then(|| Edit {
            start,
            end: start + current.chars().count(),
            text: Some(target.to_string()),
        }),
    }
}

/// How many leading chars `<` removes: one tab, or up to `tab` spaces.
fn dedent_width(blanks: &str, tab: usize) -> usize {
    if blanks.starts_with('\t') {
        return 1;
    }
    blanks
        .chars()
        .take(tab.max(1))
        .take_while(|&c| c == ' ')
        .count()
}
