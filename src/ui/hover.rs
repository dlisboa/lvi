//! A popup of plain text near the cursor, for `K` (hover). Any key closes
//! it, and the key then runs as usual.

use super::compositor::{Component, EventResult};
use super::popup::{Anchor, draw_box, pad_x, place};
use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::input::key::KeyEvent;

/// The most lines that the popup shows.
const MAX_LINES: usize = 20;

/// The hover popup.
#[derive(Debug)]
pub struct Hover {
    lines: Vec<String>,
    anchor: (u16, u16),
}

impl Hover {
    /// A popup with `text` below (or above) the cell `anchor`.
    pub fn new(text: &str, anchor: (u16, u16)) -> Self {
        let lines = text.lines().take(MAX_LINES).map(str::to_string).collect();
        Self { lines, anchor }
    }
}

impl Component for Hover {
    fn render(&self, screen: Rect, surface: &mut Surface, editor: &Editor) {
        let theme = &editor.config.theme;
        let width = self
            .lines
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0);
        let w = u16::try_from(width + 4).unwrap_or(u16::MAX);
        let h = u16::try_from(self.lines.len() + 2).unwrap_or(u16::MAX);
        let rect = place(Anchor::Cursor(self.anchor.0, self.anchor.1), w, h, screen);
        let inner = draw_box(surface, rect, "", theme.popup_border, theme.popup);
        let padded = pad_x(inner, 1);
        for (i, line) in self.lines.iter().enumerate().take(usize::from(padded.h)) {
            let y = padded.y + u16::try_from(i).unwrap_or(0);
            surface.set_str(padded.x, y, line, theme.popup, padded.right());
        }
    }

    fn handle_key(&mut self, _key: KeyEvent, _editor: &mut Editor) -> EventResult {
        EventResult::Close { pass_on: true }
    }

    fn name(&self) -> &'static str {
        "hover"
    }
}
