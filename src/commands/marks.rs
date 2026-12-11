//! Marks and the jumplist: `m{a-z}`, `<C-o>`, `<C-i>`.
//!
//! Marks are stored in the document (`Document::marks`), so that every
//! edit maps them (see `Document::apply`). `'x` and `` `x `` are motions
//! (`Motion::Mark`). The special marks are `'` (the position before the
//! last jump, set by `Editor::push_jump`) and `.` (the last change).
//!
//! The jumplist holds the positions before jumps. `<C-o>` goes back,
//! `<C-i>` (or `<Tab>`) goes forward. The first `<C-o>` also adds the
//! current position, so that `<C-i>` can return to it.

use crate::command;
use crate::core::cursor::Cursor;
use crate::core::position::clamp_normal;
use crate::editor::Editor;

command!(
    set_mark,
    "Set a mark at the cursor (m{a-z} or m{A-Z})",
    |cx| {
        if let Some(name) = cx.char_arg.filter(char::is_ascii_alphabetic) {
            let (view, doc) = cx.editor.current_mut();
            doc.marks.insert(name, view.cursors.primary().pos);
        }
    }
);

command!(
    jump_back,
    "Go to the previous position in the jumplist (<C-o>)",
    |cx| {
        for _ in 0..cx.count_or(1) {
            if !step_back(cx.editor) {
                break;
            }
        }
    }
);

command!(
    jump_forward,
    "Go to the next position in the jumplist (<C-i>)",
    |cx| {
        for _ in 0..cx.count_or(1) {
            let editor = &mut *cx.editor;
            if editor.jump_index + 1 >= editor.jumps.len() {
                break;
            }
            editor.jump_index += 1;
            let pos = editor.jumps[editor.jump_index];
            go_to(editor, pos);
        }
    }
);

/// One `<C-o>`. Return false at the start of the list.
fn step_back(editor: &mut Editor) -> bool {
    if editor.jump_index == editor.jumps.len() {
        let pos = editor.current().0.cursors.primary().pos;
        editor.jumps.push(pos);
    }
    if editor.jump_index == 0 {
        return false;
    }
    editor.jump_index -= 1;
    let pos = editor.jumps[editor.jump_index];
    go_to(editor, pos);
    true
}

fn go_to(editor: &mut Editor, pos: usize) {
    let (view, doc) = editor.current_mut();
    *view.cursors.primary_mut() = Cursor::at(clamp_normal(&doc.text, pos));
}
