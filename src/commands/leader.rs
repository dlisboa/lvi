//! The `<Space>` leader commands that are not in other modules.
//!
//! `<Space>y` and `<Space>p` are `y`/`p` with the clipboard register `+`
//! (`pbcopy`, `pbpaste`). The pickers (`f b s d`) arrive in Phase 3; until
//! then they show a message.

use super::{Command, Context, Operator, edit, operators, visual};
use crate::command;
use crate::editor::mode::Mode;

command!(
    clipboard_yank,
    "Yank the lines, or the selection, to the clipboard (<Space>y)",
    |cx| {
        cx.editor.register = Some('+');
        if matches!(cx.editor.mode, Mode::Visual(_)) {
            run_with_clipboard(cx, &visual::visual_yank);
        } else {
            operators::operate_lines(cx.editor, Operator::Yank, cx.count);
        }
    }
);

command!(
    clipboard_paste,
    "Paste from the clipboard (<Space>p)",
    |cx| {
        cx.editor.register = Some('+');
        if matches!(cx.editor.mode, Mode::Visual(_)) {
            run_with_clipboard(cx, &visual::visual_paste);
        } else {
            run_with_clipboard(cx, &edit::paste_after);
        }
    }
);

command!(
    clear_highlight,
    "Clear the search highlight, as :nohlsearch (<Space>/)",
    |cx| {
        cx.editor.hlsearch = false;
    }
);

command!(not_yet, "A picker: not yet, it arrives in Phase 3", |cx| {
    cx.editor.set_info("not yet: arrives in phase 3");
});

/// Run `command` with the register `+`.
fn run_with_clipboard(cx: &mut Context<'_>, command: &Command) {
    let mut inner = Context {
        editor: cx.editor,
        count: cx.count,
        register: Some('+'),
        char_arg: None,
        char_arg2: None,
    };
    (command.run)(&mut inner);
}
