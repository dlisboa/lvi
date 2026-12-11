//! The editor mode.

/// The mode decides which keymap handles a key. Phase 2 adds Visual and
/// Replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Normal mode: keys are commands.
    #[default]
    Normal,
    /// Insert mode: keys insert text.
    Insert,
    /// Command-line mode: keys edit the `:` or `/` line.
    Command,
}

impl Mode {
    /// The short label in the status line, as in Helix.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Normal => "NOR",
            Mode::Insert => "INS",
            Mode::Command => "CMD",
        }
    }
}
