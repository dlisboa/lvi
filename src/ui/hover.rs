//! A Markdown-rendered popup near the cursor, for `K` (hover) and `<C-k>`
//! (signature help). Any key closes it, and the key then runs as usual.

use super::compositor::{Component, EventResult};
use super::markdown::{MdLine, render_lines};
use super::popup::{Anchor, draw_box, pad_x, place};
use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::input::key::KeyEvent;

/// The most lines that the popup shows.
const MAX_LINES: usize = 20;

/// The widest a hover popup gets, in cells.
const MAX_WIDTH: usize = 72;

/// The width of a row in cells. A rule takes the width of the popup, so
/// it adds nothing here.
fn row_width(row: &MdLine) -> usize {
    match row {
        MdLine::Text(line) => line.width(),
        MdLine::Rule => 0,
    }
}

/// The hover / signature-help popup.
#[derive(Debug)]
pub struct Hover {
    markdown: String,
    anchor: (u16, u16),
}

impl Hover {
    /// A Markdown popup with `text` below (or above) the cell `anchor`.
    pub fn new(text: &str, anchor: (u16, u16)) -> Self {
        Self {
            markdown: text.to_string(),
            anchor,
        }
    }
}

impl Component for Hover {
    fn render(&self, screen: Rect, surface: &mut Surface, editor: &Editor) {
        let theme = &editor.config.theme;
        let max_text_w = usize::from(screen.w.saturating_sub(4)).clamp(10, MAX_WIDTH);
        let lines = render_lines(&self.markdown, max_text_w, theme);
        let shown: Vec<_> = lines.into_iter().take(MAX_LINES).collect();
        if shown.is_empty() {
            return;
        }
        // A code line does not wrap. Cut it at the border, not past MAX_WIDTH.
        let width = shown.iter().map(row_width).max().unwrap_or(1);
        let width = width.clamp(1, max_text_w);
        let w = u16::try_from(width + 4).unwrap_or(u16::MAX);
        let h = u16::try_from(shown.len() + 2).unwrap_or(u16::MAX);
        let rect = place(Anchor::Cursor(self.anchor.0, self.anchor.1), w, h, screen);
        let inner = draw_box(surface, rect, "", theme.popup_border, theme.popup);
        let padded = pad_x(inner, 1);
        let rule_style = theme.popup.patch(theme.popup_border);
        for (i, row) in shown.iter().enumerate().take(usize::from(padded.h)) {
            let y = padded.y + u16::try_from(i).unwrap_or(0);
            match row {
                MdLine::Text(line) => line.draw(surface, padded.x, y, theme.popup, padded.right()),
                MdLine::Rule => {
                    let rule = "─".repeat(usize::from(padded.w));
                    surface.set_str(padded.x, y, &rule, rule_style, padded.right());
                }
            }
        }
    }

    fn handle_key(&mut self, _key: KeyEvent, _editor: &mut Editor) -> EventResult {
        EventResult::Close { pass_on: true }
    }

    fn name(&self) -> &'static str {
        "hover"
    }
}
