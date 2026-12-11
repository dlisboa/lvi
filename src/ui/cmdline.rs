//! The last row of the screen: the command line in `Mode::Command`, else
//! the message. A message of several lines (for example `:ls`) covers the
//! rows above the last row; the next key closes it.

use super::menu::{Menu, SimpleItem};
use super::popup::Anchor;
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
    if editor.mode == Mode::Command {
        draw_completion(editor, surface);
        return draw_command_line(editor, area, surface);
    }
    match &editor.message {
        Some(message) => draw_message(editor, message, area, surface),
        None => draw_diagnostic(editor, area, surface),
    }
    None
}

/// The completion popup above the command line, when `<Tab>` completion is
/// open.
fn draw_completion(editor: &Editor, surface: &mut Surface) {
    let Some(comp) = &editor.cmdline.completion else {
        return;
    };
    if comp.items.is_empty() {
        return;
    }
    let items: Vec<SimpleItem> = comp
        .items
        .iter()
        .map(|i| SimpleItem {
            text: i.text.clone(),
            doc: i.doc.clone(),
        })
        .collect();
    let mut menu = Menu::new(items).with_max_rows(10);
    menu.set_selected(comp.index);
    menu.render(
        Anchor::AboveCmdline,
        surface.area,
        surface,
        &editor.config.theme,
    );
}

/// The command line: the prefix (or the prompt label), the text, and the
/// cursor cell.
fn draw_command_line(editor: &Editor, area: Rect, surface: &mut Surface) -> Option<(u16, u16)> {
    let line = &editor.cmdline;
    let lead = if line.label.is_empty() {
        line.prefix.to_string()
    } else {
        line.label.clone()
    };
    let text = format!("{lead}{}", line.text);
    surface.set_str(
        area.x,
        area.y,
        &text,
        editor.config.theme.text,
        area.right(),
    );
    let before: String = line.text.chars().take(line.cursor).collect();
    let x = surface_width(&before)
        .saturating_add(surface_width(&lead))
        .saturating_add(area.x);
    (x < area.right()).then_some((x, area.y))
}

/// The message. A message of several lines covers the rows above the
/// last row.
fn draw_message(
    editor: &Editor,
    message: &crate::editor::message::Message,
    area: Rect,
    surface: &mut Surface,
) {
    let theme = &editor.config.theme;
    let style = match message.level {
        Level::Info => theme.message_info,
        Level::Warn | Level::Error => theme.message_error,
    };
    let lines: Vec<&str> = message.text.lines().collect();
    let above = u16::try_from(lines.len().saturating_sub(1)).unwrap_or(u16::MAX);
    let top = area.y.saturating_sub(above);
    for (i, line) in lines.iter().enumerate() {
        let y = top + u16::try_from(i).unwrap_or(0);
        if y > area.y {
            break;
        }
        surface.fill(Rect::new(area.x, y, area.w, 1), theme.text);
        surface.set_str(area.x, y, line, style, area.right());
    }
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
