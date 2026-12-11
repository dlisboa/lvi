//! The escape sequences that lvi writes to the terminal.
//!
//! Each sequence that lvi writes is listed here and in `docs/terminal.md`.
//! The VT parser in the tests (Task 1.12) accepts only these sequences, so
//! an undocumented sequence fails a test.
//!
//! Task 1.6 adds `sgr` for colors and text attributes, next to `Style`.

/// Switch to the alternate screen. The shell screen comes back on exit.
pub const ENTER_ALT_SCREEN: &str = "\x1b[?1049h";
/// Switch back to the normal screen.
pub const LEAVE_ALT_SCREEN: &str = "\x1b[?1049l";
/// Hide the cursor (during a frame).
pub const HIDE_CURSOR: &str = "\x1b[?25l";
/// Show the cursor.
pub const SHOW_CURSOR: &str = "\x1b[?25h";
/// Begin a synchronized update: the terminal shows nothing until `SYNC_END`.
pub const SYNC_BEGIN: &str = "\x1b[?2026h";
/// End a synchronized update.
pub const SYNC_END: &str = "\x1b[?2026l";
/// Ask the terminal to mark pasted text (`ESC [200~` … `ESC [201~`).
pub const ENABLE_BRACKETED_PASTE: &str = "\x1b[?2004h";
/// Stop marking pasted text.
pub const DISABLE_BRACKETED_PASTE: &str = "\x1b[?2004l";
/// Ask the terminal to report focus changes (`ESC [I`, `ESC [O`).
pub const ENABLE_FOCUS_EVENTS: &str = "\x1b[?1004h";
/// Stop reporting focus changes.
pub const DISABLE_FOCUS_EVENTS: &str = "\x1b[?1004l";
/// Reset all text attributes and colors.
pub const RESET_STYLE: &str = "\x1b[0m";
/// Clear the whole screen.
pub const CLEAR_SCREEN: &str = "\x1b[2J";

/// The shape of the terminal cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    /// A block, for normal mode.
    #[default]
    Block,
    /// A vertical bar, for insert mode.
    Bar,
    /// An underline, for replace and operator-pending modes.
    Underline,
}

/// Move the cursor to column `x`, row `y`, both counted from 0.
pub fn move_to(x: u16, y: u16) -> String {
    format!("\x1b[{};{}H", u32::from(y) + 1, u32::from(x) + 1)
}

/// Set the cursor shape (DECSCUSR, steady forms).
pub fn cursor_shape(shape: CursorShape) -> &'static str {
    match shape {
        CursorShape::Block => "\x1b[2 q",
        CursorShape::Bar => "\x1b[6 q",
        CursorShape::Underline => "\x1b[4 q",
    }
}

/// Restore the cursor shape that the user configured in the terminal.
pub const DEFAULT_CURSOR_SHAPE: &str = "\x1b[0 q";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_to_is_one_based() {
        assert_eq!(move_to(0, 0), "\x1b[1;1H");
        assert_eq!(move_to(9, 4), "\x1b[5;10H");
    }
}
