//! The start screen shown when lvi starts with no file.
//!
//! Draws a centered header, a few key hints, and recent files using the
//! terminal's own background (`Theme::text`). Disappears on the first edit.

use super::style::Style;
use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;

/// Key hints shown on the start screen.
const HINTS: [(&str, &str); 4] = [
    ("<Space>f", "Find files"),
    ("<Space>g", "Search across files"),
    (":help   ", "Open documentation"),
    (":q      ", "Quit lvi"),
];

/// Draw the centered start screen inside `area` (above the status line).
pub fn render(editor: &Editor, area: Rect, surface: &mut Surface) {
    let theme = &editor.config.theme;
    let title = format!("lvi {}", crate::VERSION);
    let subtitle = "vi motions, Helix comfort";
    let recent: Vec<String> = editor
        .recent_files
        .iter()
        .take(8)
        .map(|p| p.display().to_string())
        .collect();
    let total_rows = 3
        + HINTS.len()
        + if recent.is_empty() {
            0
        } else {
            2 + recent.len()
        };
    let total_h = u16::try_from(total_rows).unwrap_or(area.h);
    let mut y = area.y + area.h.saturating_sub(total_h) / 2;

    let heading = theme.get("markup.heading").bold();
    let dim = theme.gutter;
    let key_style = Style {
        fg: theme.which_key_key.fg,
        ..Style::new()
    }
    .bold();

    draw_centered(surface, area, y, &title, heading);
    y = y.saturating_add(1);
    draw_centered(surface, area, y, subtitle, dim);
    y = y.saturating_add(2);

    let block_w = 34u16.min(area.w);
    let left = area.x + area.w.saturating_sub(block_w) / 2;
    for (keys, desc) in HINTS {
        if y >= area.bottom() {
            return;
        }
        let x = surface.set_str(left, y, keys, key_style, area.right());
        surface.set_str(x + 2, y, desc, theme.text, area.right());
        y = y.saturating_add(1);
    }
    if !recent.is_empty() && y + 2 < area.bottom() {
        y = y.saturating_add(1);
        surface.set_str(left, y, "Recent files", heading, area.right());
        y = y.saturating_add(1);
        for path in &recent {
            if y >= area.bottom() {
                break;
            }
            surface.set_str(left, y, path, dim, area.right());
            y = y.saturating_add(1);
        }
    }
}

fn draw_centered(surface: &mut Surface, area: Rect, y: u16, text: &str, style: Style) {
    if y >= area.bottom() {
        return;
    }
    let w = u16::try_from(text.chars().count()).unwrap_or(area.w);
    let x = area.x + area.w.saturating_sub(w) / 2;
    surface.set_str(x, y, text, style, area.right());
}
