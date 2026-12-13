//! The quickfix list: locations from `gr` (and later from `:grep` and
//! `:make`). `]q` and `[q` go through them. (`:copen`, `:cnext` and
//! `:cprevious` are hidden: `commands::ex::HIDDEN`.)

use std::path::PathBuf;

/// One location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickfixItem {
    /// The file.
    pub path: PathBuf,
    /// The line, from 0.
    pub line: usize,
    /// The char column in the line, from 0.
    pub col: usize,
    /// The text of the line, trimmed.
    pub text: String,
}

/// The list and the item shown now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quickfix {
    /// The items, in order.
    pub items: Vec<QuickfixItem>,
    /// The current item.
    pub index: usize,
}

impl Quickfix {
    /// The list as text, one item per line, `>` before the current one.
    /// Paths are shown relative to `cwd` where possible.
    pub fn listing(&self, cwd: &std::path::Path) -> String {
        let line = |(i, item): (usize, &QuickfixItem)| {
            let path = item.path.strip_prefix(cwd).unwrap_or(&item.path);
            let mark = if i == self.index { '>' } else { ' ' };
            format!(
                "{mark}{}:{}:{} {}",
                path.display(),
                item.line + 1,
                item.col + 1,
                item.text
            )
        };
        self.items
            .iter()
            .enumerate()
            .map(line)
            .collect::<Vec<_>>()
            .join("\n")
    }
}
