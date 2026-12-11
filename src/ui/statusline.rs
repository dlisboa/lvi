//! The status line: the last row of a view.
//!
//! ```text
//!  NOR  main.rs [+]                    12:5 40%
//! └mode┘└name, modified┘               └line:col, percent┘
//! ```
//!
//! In a narrow window, the position is left out if it does not fit after
//! the mode and the name. The blank cells at the edges of the two parts may
//! overlap.

use super::style::Style;
use super::surface::Surface;
use crate::core::position::last_line;
use crate::editor::Editor;
use crate::editor::document::Document;
use crate::editor::mode::Mode;
use crate::editor::view::View;

/// Draw the status line of `view` in the last row of its area.
pub fn render(editor: &Editor, view: &View, doc: &Document, surface: &mut Surface, focused: bool) {
    let theme = &editor.config.theme;
    let row = view.area.split_bottom(1).1;
    if row.is_empty() {
        return;
    }
    let base = if focused {
        theme.status_text
    } else {
        theme.status_inactive
    };
    surface.fill(row, base);
    let mut x = row.x;
    if focused {
        let label = format!(" {} ", editor.mode.label());
        x = surface.set_str(x, row.y, &label, mode_style(editor), row.right());
    }
    let modified = if doc.is_modified() { " [+]" } else { "" };
    let recording = match (&editor.recording, focused) {
        (Some((reg, _)), true) => format!(" recording @{reg}"),
        _ => String::new(),
    };
    let count = view.cursors.len();
    let cursors = if count > 1 {
        format!(" {count} cursors")
    } else {
        String::new()
    };
    let left = format!(" {}{modified}{recording}{cursors} ", doc.display_name());
    let x = surface.set_str(x, row.y, &left, base, row.right());
    let position = position_label(doc, view);
    let right_x = row.right().saturating_sub(width(&position));
    if right_x + 2 >= x {
        surface.set_str(right_x, row.y, &position, base, row.right());
    }
}

/// `line:col percent`, with line and col counted from 1.
fn position_label(doc: &Document, view: &View) -> String {
    let text = &doc.text;
    let pos = view.cursors.primary().pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let col = pos - text.line_to_char(line);
    let percent = (line + 1) * 100 / (last_line(text) + 1);
    format!(" {}:{} {percent}% ", line + 1, col + 1)
}

fn mode_style(editor: &Editor) -> Style {
    let theme = &editor.config.theme;
    match editor.mode {
        Mode::Normal => theme.status_normal,
        Mode::Insert => theme.status_insert,
        Mode::Command => theme.status_command,
        Mode::Visual(_) => theme.status_visual,
        Mode::Replace => theme.status_replace,
    }
}

fn width(s: &str) -> u16 {
    u16::try_from(s.chars().count()).unwrap_or(u16::MAX)
}
