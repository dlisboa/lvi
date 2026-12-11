//! A menu of choices near the cursor: code actions and completion.
//!
//! | Key | Code actions | Completion (insert mode) |
//! |---|---|---|
//! | `1`–`9` | pick that item | (typed as text) |
//! | `<C-n>` `<Down>` `<Tab>`, and `j` | next item | next item (not `j`) |
//! | `<C-p>` `<Up>` `<S-Tab>`, and `k` | previous item | previous item (not `k`) |
//! | `<CR>` | pick the item | accept the item |
//! | `<Esc>` | close | close, and `<Esc>` leaves insert mode |
//! | other keys | kept | go to insert mode; the list filters by the typed word |
//!
//! A pick pushes an `LspRequest` (`PickCodeAction`, `AcceptCompletion`)
//! with the index of the item in the full list; the app does the work.

use super::compositor::{Component, EventResult};
use super::popup::{Anchor, draw_box, place};
use super::surface::Surface;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::editor::lsp_state::LspRequest;
use crate::editor::mode::Mode;
use crate::input::key::{KeyCode, KeyEvent, Mods};

/// The most items that the menu shows at once.
const MAX_ROWS: usize = 12;

/// What the menu is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    /// Code actions: numbered, modal.
    CodeActions,
    /// Completion of the word that starts at char `start`.
    Completion {
        /// The first char of the word.
        start: usize,
    },
}

/// The menu layer.
#[derive(Debug)]
pub struct Menu {
    kind: MenuKind,
    items: Vec<String>,
    selected: usize,
    anchor: (u16, u16),
}

impl Menu {
    /// A menu of `items` at the cell `anchor`.
    pub fn new(kind: MenuKind, items: Vec<String>, anchor: (u16, u16)) -> Self {
        Self {
            kind,
            items,
            selected: 0,
            anchor,
        }
    }

    /// The indices of the items to show: all code actions, or the
    /// completions that start with the typed word.
    fn visible(&self, editor: &Editor) -> Vec<usize> {
        let MenuKind::Completion { start } = self.kind else {
            return (0..self.items.len()).collect();
        };
        let (view, doc) = editor.current();
        let cursor = view.cursors.primary().pos.min(doc.text.len_chars());
        let prefix = doc
            .text
            .slice(start.min(cursor)..cursor)
            .to_string()
            .to_lowercase();
        let matches = |i: &usize| self.items[*i].to_lowercase().starts_with(&prefix);
        (0..self.items.len()).filter(matches).collect()
    }

    /// Move the selection by `delta`, with wrap-around.
    fn step(&mut self, count: usize, forward: bool) {
        if count > 0 {
            self.selected = if forward {
                (self.selected + 1) % count
            } else {
                (self.selected + count - 1) % count
            };
        }
    }

    /// The label of item `i` as shown.
    fn label(&self, i: usize, row: usize) -> String {
        match self.kind {
            MenuKind::CodeActions => format!("{}. {}", row + 1, self.items[i]),
            MenuKind::Completion { .. } => self.items[i].clone(),
        }
    }

    fn pick(&self, editor: &mut Editor, item: usize) -> EventResult {
        let request = match self.kind {
            MenuKind::CodeActions => LspRequest::PickCodeAction(item),
            MenuKind::Completion { .. } => LspRequest::AcceptCompletion(item),
        };
        editor.lsp_requests.push(request);
        EventResult::Close { pass_on: false }
    }
}

impl Component for Menu {
    fn render(&self, screen: Rect, surface: &mut Surface, editor: &Editor) {
        let visible = self.visible(editor);
        if visible.is_empty() {
            return;
        }
        let theme = &editor.config.theme;
        let rows: Vec<String> = visible
            .iter()
            .take(MAX_ROWS)
            .enumerate()
            .map(|(r, &i)| self.label(i, r))
            .collect();
        let width = rows.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let w = u16::try_from(width + 4).unwrap_or(u16::MAX);
        let h = u16::try_from(rows.len() + 2).unwrap_or(u16::MAX);
        let rect = place(Anchor::Cursor(self.anchor.0, self.anchor.1), w, h, screen);
        let inner = draw_box(surface, rect, "", theme.popup_border, theme.popup);
        for (row, text) in rows.iter().enumerate().take(usize::from(inner.h)) {
            let y = inner.y + u16::try_from(row).unwrap_or(0);
            let style = if row == self.selected {
                theme.popup_selected
            } else {
                theme.popup
            };
            surface.fill(Rect::new(inner.x, y, inner.w, 1), style);
            surface.set_str(inner.x + 1, y, text, style, inner.right());
        }
    }

    fn handle_key(&mut self, key: KeyEvent, editor: &mut Editor) -> EventResult {
        let visible = self.visible(editor);
        let modal = self.kind == MenuKind::CodeActions;
        self.selected = self.selected.min(visible.len().saturating_sub(1));
        match (key.code, key.mods) {
            (KeyCode::Esc, _) => EventResult::Close { pass_on: !modal },
            (KeyCode::Enter, _) => match visible.get(self.selected) {
                Some(&item) => self.pick(editor, item),
                None => EventResult::Close { pass_on: true },
            },
            (KeyCode::Down | KeyCode::Tab, _) | (KeyCode::Char('n'), Mods::CTRL) => {
                self.step(visible.len(), true);
                EventResult::Consumed
            }
            (KeyCode::Up | KeyCode::BackTab, _) | (KeyCode::Char('p'), Mods::CTRL) => {
                self.step(visible.len(), false);
                EventResult::Consumed
            }
            (KeyCode::Char(c @ ('j' | 'k')), Mods::NONE) if modal => {
                self.step(visible.len(), c == 'j');
                EventResult::Consumed
            }
            (KeyCode::Char(c @ '1'..='9'), Mods::NONE) if modal => {
                let row = c
                    .to_digit(10)
                    .and_then(|d| usize::try_from(d).ok())
                    .unwrap_or(1)
                    - 1;
                visible
                    .get(row)
                    .map_or(EventResult::Consumed, |&item| self.pick(editor, item))
            }
            _ if modal => EventResult::Consumed,
            _ => EventResult::Ignored,
        }
    }

    fn name(&self) -> &'static str {
        "menu"
    }

    fn is_stale(&self, editor: &Editor) -> bool {
        match self.kind {
            MenuKind::CodeActions => false,
            MenuKind::Completion { start } => {
                let cursor = editor.current().0.cursors.primary().pos;
                editor.mode != Mode::Insert || cursor < start || self.visible(editor).is_empty()
            }
        }
    }
}
