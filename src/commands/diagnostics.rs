//! Jump between the diagnostics of the language server: `]d` and `[d`.
//!
//! Both wrap around the end of the file, as in Neovim. They clear the
//! message, so the message line shows the diagnostic under the cursor
//! (`ui::cmdline`).

use crate::command;
use crate::core::cursor::Cursor;
use crate::editor::Editor;

command!(next_diagnostic, "Go to the next diagnostic (]d)", |cx| {
    jump(cx.editor, true, cx.count_or(1));
});

command!(
    prev_diagnostic,
    "Go to the previous diagnostic ([d)",
    |cx| {
        jump(cx.editor, false, cx.count_or(1));
    }
);

/// Move the cursor `count` diagnostics forward or back.
fn jump(editor: &mut Editor, forward: bool, count: usize) {
    let (view, doc) = editor.current();
    let mut starts: Vec<usize> = doc.diagnostics.iter().map(|d| d.range.0).collect();
    starts.dedup();
    if starts.is_empty() {
        editor.failed = true;
        return editor.set_error("No diagnostics");
    }
    let mut pos = view.cursors.primary().pos;
    for _ in 0..count {
        pos = if forward {
            starts
                .iter()
                .copied()
                .find(|&s| s > pos)
                .unwrap_or(starts[0])
        } else {
            let last = starts[starts.len() - 1];
            starts
                .iter()
                .rev()
                .copied()
                .find(|&s| s < pos)
                .unwrap_or(last)
        };
    }
    editor.push_jump();
    editor.message = None;
    let (view, doc) = editor.current_mut();
    *view.cursors.primary_mut() = Cursor::at(crate::core::position::clamp_normal(&doc.text, pos));
}
