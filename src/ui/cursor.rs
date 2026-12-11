//! The terminal cursor: its shape and where it goes after a frame.
//!
//! The UI decides the cursor state (`ui::render` returns it). The backend
//! writes it to the terminal.

/// The shape of the terminal cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    /// A block, for normal mode.
    #[default]
    Block,
    /// A vertical bar, for insert and command-line modes.
    Bar,
    /// An underline, for replace and operator-pending modes.
    Underline,
}

/// Where the terminal cursor goes after a frame, and its shape. With no
/// position, the cursor stays hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CursorState {
    /// The cursor cell, or `None` to hide the cursor.
    pub pos: Option<(u16, u16)>,
    /// The cursor shape.
    pub shape: CursorShape,
}
