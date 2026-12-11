//! Normal-mode commands that are not motions or operators.

use crate::command;

command!(
    collapse_cursors,
    "Keep only the primary cursor and clear the message",
    |cx| {
        cx.editor.current_mut().0.cursors.collapse_to_primary();
        cx.editor.message = None;
    }
);
