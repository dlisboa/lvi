//! Test helpers. Unit tests, integration tests and `xtask` use them.
//!
//! See `docs/testing.md` (Task 1.12) for the three test layers.

pub mod fake_agent;
pub mod fake_lsp;
pub mod harness;
pub mod markup;
pub mod pty;
pub mod snapshot;
pub mod svg;
pub mod vt;

use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::ui::cursor::CursorState;
use crate::ui::render::render;
use crate::ui::surface::Surface;

/// Lay out and draw `editor` on a `w` × `h` screen. Return the frame and
/// the cursor state.
pub fn render_editor(editor: &mut Editor, w: u16, h: u16) -> (Surface, CursorState) {
    editor.prepare_frame(w, h);
    let mut surface = Surface::new(Rect::new(0, 0, w, h));
    let cursor = render(editor, &mut surface);
    (surface, cursor)
}
