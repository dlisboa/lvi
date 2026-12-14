//! The escape sequences that vibi writes to the terminal.
//!
//! Each sequence that vibi writes is listed here and in `docs/terminal.md`.
//! The VT parser in the tests (Task 1.12) accepts only these sequences, so
//! an undocumented sequence fails a test.
//!
//! `sgr` turns a `ui::style::Style` into one SGR sequence.

use crate::ui::cursor::CursorShape;
use crate::ui::style::{Color, Modifiers, Style};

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
/// Ask the terminal to report the left button, the wheel and motion with
/// the button down (1002), with SGR coordinates (1006): `ESC [ < b ; x ; y M`.
/// The terminal then keeps the text selection for `Shift`+drag.
pub const ENABLE_MOUSE: &str = "\x1b[?1002h\x1b[?1006h";
/// Stop reporting the mouse.
pub const DISABLE_MOUSE: &str = "\x1b[?1006l\x1b[?1002l";
/// Ask the terminal to report a change of its color scheme (mode 2031,
/// `ESC [ ? 997 ; n n`). A terminal without the mode ignores this.
pub const ENABLE_SCHEME_EVENTS: &str = "\x1b[?2031h";
/// Stop reporting color scheme changes.
pub const DISABLE_SCHEME_EVENTS: &str = "\x1b[?2031l";
/// Ask for the background color (OSC 11). The reply is
/// `ESC ] 11 ; rgb:… ST`.
pub const QUERY_BACKGROUND: &str = "\x1b]11;?\x1b\\";
/// Ask the terminal to use the kitty keyboard protocol, level 1: keys that
/// have no distinct legacy code (Ctrl with a digit, for example `<C-9>`)
/// arrive as `ESC [ code ; mods u`. A terminal without the protocol ignores
/// this. The sequence pushes a mode; `DISABLE_KEY_REPORTING` pops it.
pub const ENABLE_KEY_REPORTING: &str = "\x1b[>1u";
/// Go back to the key mode that the terminal had before.
pub const DISABLE_KEY_REPORTING: &str = "\x1b[<u";
/// Reset all text attributes and colors.
pub const RESET_STYLE: &str = "\x1b[0m";
/// Clear the whole screen.
pub const CLEAR_SCREEN: &str = "\x1b[2J";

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

/// One SGR sequence that sets exactly `style`: it starts with `0` (reset),
/// then adds the attributes and the colors. A full reset each time makes
/// the result independent of the style that was active before.
pub fn sgr(style: &Style) -> String {
    sgr_for(style, true)
}

/// The SGR sequence for `style`. Without `truecolor`, 24-bit colors become
/// the nearest of the 256 colors (`Color::to_256`).
pub fn sgr_for(style: &Style, truecolor: bool) -> String {
    let color = |c: Option<Color>| c.map(|c| if truecolor { c } else { c.to_256() });
    let mut codes = vec!["0".to_string()];
    let m = style.mods;
    for (flag, code) in [
        (Modifiers::BOLD, "1"),
        (Modifiers::DIM, "2"),
        (Modifiers::ITALIC, "3"),
        (Modifiers::UNDERLINE, "4"),
        (Modifiers::UNDERCURL, "4:3"),
        (Modifiers::REVERSE, "7"),
    ] {
        if m.contains(flag) {
            codes.push(code.to_string());
        }
    }
    codes.extend(color(style.fg).and_then(|c| color_code(c, 38)));
    codes.extend(color(style.bg).and_then(|c| color_code(c, 48)));
    codes.extend(color(style.underline_color).and_then(|c| color_code(c, 58)));
    format!("\x1b[{}m", codes.join(";"))
}

/// The SGR parameters for a color. `base` is 38 (text), 48 (background)
/// or 58 (underline). `Reset` needs no parameter after the leading `0`.
fn color_code(color: Color, base: u8) -> Option<String> {
    match color {
        Color::Reset => None,
        Color::Indexed(i) => Some(format!("{base};5;{i}")),
        Color::Rgb(r, g, b) => Some(format!("{base};2;{r};{g};{b}")),
    }
}

/// Restore the cursor shape that the user configured in the terminal.
pub const DEFAULT_CURSOR_SHAPE: &str = "\x1b[0 q";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sgr_full_style() {
        let style = Style::new()
            .fg(Color::Rgb(1, 2, 3))
            .bg(Color::Indexed(4))
            .bold();
        assert_eq!(sgr(&style), "\x1b[0;1;38;2;1;2;3;48;5;4m");
        assert_eq!(sgr(&Style::new()), "\x1b[0m");
    }

    #[test]
    fn move_to_is_one_based() {
        assert_eq!(move_to(0, 0), "\x1b[1;1H");
        assert_eq!(move_to(9, 4), "\x1b[5;10H");
    }
}
