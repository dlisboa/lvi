//! The editor mode.

pub use crate::core::selection::VisualKind;

/// The mode decides which keymap handles a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Normal mode: keys are commands.
    #[default]
    Normal,
    /// Insert mode: keys insert text.
    Insert,
    /// Command-line mode: keys edit the `:` or `/` line.
    Command,
    /// A visual mode: the cursors have anchors, and operators act on the
    /// selection.
    Visual(VisualKind),
    /// Replace mode (`R`): typed chars overwrite the text.
    Replace,
}

impl Mode {
    /// The short label in the status line, as in Helix.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Normal => "NOR",
            Mode::Insert => "INS",
            Mode::Command => "CMD",
            Mode::Visual(VisualKind::Char) => "VIS",
            Mode::Visual(VisualKind::Line) => "V-L",
            Mode::Visual(VisualKind::Block) => "V-B",
            Mode::Replace => "REP",
        }
    }
}
