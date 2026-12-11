//! Registers: where yanked and deleted text goes.
//!
//! Phase 1 has only the unnamed register (`""`). Phase 2 adds the named
//! registers `a`–`z`, the numbered registers, `_`, and `+` for the macOS
//! clipboard.

/// Yanked or deleted text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yank {
    /// The text. A linewise yank always ends with `\n`.
    pub text: String,
    /// True if the text is whole lines: `p` then pastes it below the line.
    pub linewise: bool,
}

/// All registers.
#[derive(Debug, Clone, Default)]
pub struct Registers {
    unnamed: Option<Yank>,
}

impl Registers {
    /// Store a yank. Phase 1 ignores the register name.
    pub fn set(&mut self, _name: Option<char>, yank: Yank) {
        self.unnamed = Some(yank);
    }

    /// The text for a paste, if any.
    pub fn get(&self, _name: Option<char>) -> Option<&Yank> {
        self.unnamed.as_ref()
    }
}
