//! The last row of the screen: the command line in `Mode::Command`, else
//! the message.

use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::editor::message::Level;
use crate::editor::mode::Mode;

/// Draw the last row. In command-line mode, return the cursor cell.
pub fn render(editor: &Editor, area: Rect, surface: &mut Surface) -> Option<(u16, u16)> {
    if area.is_empty() {
        return None;
    }
    let theme = &editor.config.theme;
    if editor.mode == Mode::Command {
        let line = &editor.cmdline;
        let text = format!("{}{}", line.prefix, line.text);
        surface.set_str(area.x, area.y, &text, theme.text, area.right());
        let before: String = line.text.chars().take(line.cursor).collect();
        let x = surface_width(&before)
            .saturating_add(1)
            .saturating_add(area.x);
        return (x < area.right()).then_some((x, area.y));
    }
    if let Some(message) = &editor.message {
        let style = match message.level {
            Level::Info => theme.message_info,
            Level::Warn | Level::Error => theme.message_error,
        };
        surface.set_str(area.x, area.y, &message.text, style, area.right());
    }
    None
}

/// The number of cells that `s` uses.
fn surface_width(s: &str) -> u16 {
    let cells: usize = s
        .chars()
        .map(|c| crate::core::width::char_width(c, 1, 0))
        .sum();
    u16::try_from(cells).unwrap_or(u16::MAX)
}
