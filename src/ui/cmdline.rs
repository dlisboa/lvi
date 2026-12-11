//! The last row of the screen: the command line in `Mode::Command`, else
//! the message. A message of several lines (for example `:ls`) covers the
//! rows above the last row; the next key closes it.

use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::editor::lsp_state::diagnostic_at;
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
        let lead = if line.label.is_empty() {
            line.prefix.to_string()
        } else {
            line.label.clone()
        };
        let text = format!("{lead}{}", line.text);
        surface.set_str(area.x, area.y, &text, theme.text, area.right());
        let before: String = line.text.chars().take(line.cursor).collect();
        let x = surface_width(&before)
            .saturating_add(surface_width(&lead))
            .saturating_add(area.x);
        return (x < area.right()).then_some((x, area.y));
    }
    if editor.message.is_none() {
        draw_diagnostic(editor, area, surface);
    }
    if let Some(message) = &editor.message {
        let style = match message.level {
            Level::Info => theme.message_info,
            Level::Warn | Level::Error => theme.message_error,
        };
        let lines: Vec<&str> = message.text.lines().collect();
        let top = area
            .y
            .saturating_sub(u16::try_from(lines.len().saturating_sub(1)).unwrap_or(u16::MAX));
        for (i, line) in lines.iter().enumerate() {
            let y = top + u16::try_from(i).unwrap_or(0);
            if y > area.y {
                break;
            }
            surface.fill(Rect::new(area.x, y, area.w, 1), theme.text);
            surface.set_str(area.x, y, line, style, area.right());
        }
    }
    None
}

/// In normal mode, with no message: the diagnostic under the cursor.
fn draw_diagnostic(editor: &Editor, area: Rect, surface: &mut Surface) {
    if editor.mode != Mode::Normal {
        return;
    }
    let (view, doc) = editor.current();
    let pos = view.cursors.primary().pos;
    if let Some(diag) = diagnostic_at(&doc.diagnostics, pos) {
        let style = super::editor_view::severity_style(&editor.config.theme, diag.severity);
        let source = diag
            .source
            .as_deref()
            .map_or_else(String::new, |s| format!("{s}: "));
        let text = format!("{source}{}", diag.message.lines().next().unwrap_or(""));
        surface.set_str(area.x, area.y, &text, style, area.right());
    }
}

/// The number of cells that `s` uses.
fn surface_width(s: &str) -> u16 {
    let cells: usize = s
        .chars()
        .map(|c| crate::core::width::char_width(c, 1, 0))
        .sum();
    u16::try_from(cells).unwrap_or(u16::MAX)
}
