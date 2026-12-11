//! Move the cursors with a motion, in normal mode.
//!
//! Each cursor moves on its own. A motion that fails leaves its cursor
//! where it is. The result is clamped with `clamp_normal`, because in
//! normal mode the cursor is always on a char (see `core::motion`).

use crate::core::motion::{Motion, MotionCtx, apply_motion};
use crate::core::position::clamp_normal;
use crate::editor::Editor;

/// Move each cursor of the focused view with `motion`.
pub fn move_cursors(editor: &mut Editor, motion: Motion, count: Option<usize>) {
    if let Motion::FindChar(search) = motion {
        editor.last_find = Some(search);
    }
    let ctx = MotionCtx {
        tab_width: editor.config.options.tab_width,
        last_find: editor.last_find,
    };
    let (view, doc) = editor.current_mut();
    for cursor in view.cursors.iter_mut() {
        if let Some(result) = apply_motion(&doc.text, cursor, motion, count, &ctx) {
            cursor.pos = clamp_normal(&doc.text, result.pos);
            cursor.want_col = result.want_col;
        }
    }
    view.cursors.normalize();
}
