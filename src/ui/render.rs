//! Draw one frame: the views, then the command line.
//!
//! ```text
//! ┌──────────────────────────────┐
//! │  1 fn main() {               │ ← view: gutter + text   (editor_view)
//! │  2 }                         │
//! │    ~                         │
//! │ NOR  main.rs [+]      2:1 66%│ ← status line of the view (statusline)
//! │:w                            │ ← command line / messages (cmdline)
//! └──────────────────────────────┘
//! ```
//!
//! `Editor::prepare_frame` sets the view areas and the scroll position
//! first. This module only reads the editor.

use super::cursor::{CursorShape, CursorState};
use super::surface::Surface;
use super::{cmdline, editor_view, start_screen, statusline};
use crate::editor::Editor;
use crate::editor::mode::Mode;

/// Draw the editor into `surface`. Return the terminal cursor state.
pub fn render(editor: &Editor, surface: &mut Surface) -> CursorState {
    let area = surface.area;
    surface.fill(area, editor.config.theme.text);
    let mut cursor = None;
    let showing_start = editor.show_start_screen
        && editor.views.len() == 1
        && editor.mode == Mode::Normal
        && editor.current().1.path.is_none()
        && editor.current().1.text.len_chars() == 0;
    if showing_start {
        let (view, doc) = editor.current();
        start_screen::render(editor, view.text_area(), surface);
        statusline::render(editor, view, doc, surface, true);
    } else {
        for view in editor.views.values() {
            let focused = view.id == editor.focus;
            let pos = editor_view::render(editor, view, surface, focused);
            if focused {
                cursor = pos;
            }
        }
        for sep in editor.layout.separators(editor.views_area) {
            for y in sep.y..sep.bottom() {
                surface.set_str(sep.x, y, "│", editor.config.theme.gutter, sep.right());
            }
        }
    }
    let cmd_area = area.split_bottom(1).1;
    let cmd_cursor = cmdline::render(editor, cmd_area, surface);
    if editor.mode == Mode::Command {
        cursor = cmd_cursor;
    }
    CursorState {
        pos: cursor,
        shape: cursor_shape(editor.mode),
    }
}

/// The cursor shape for each mode.
fn cursor_shape(mode: Mode) -> CursorShape {
    match mode {
        Mode::Normal | Mode::Visual(_) => CursorShape::Block,
        Mode::Insert | Mode::Command => CursorShape::Bar,
        Mode::Replace => CursorShape::Underline,
    }
}
