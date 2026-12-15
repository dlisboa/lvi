//! Fuzzy picker commands (`<Space>f`, `<Space>b`, `<Space>s`, `<Space>d`, …)
//! and their ex-command equivalents (`:find-file`, `:buffer-picker`, `:symbols`,
//! `:grep`, `:recent`), and the undo tree picker (`:undo`).

use crate::command;
use crate::commands::ex::{ExArgs, ExCommand};
use crate::editor::{Editor, PickerRequest};

command!(find_files, "Open the file fuzzy picker (<Space>f)", |cx| {
    cx.editor.picker_request = Some(PickerRequest::Files);
});

command!(
    pick_buffers,
    "Open the buffer fuzzy picker (<Space>b)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::Buffers);
    }
);

command!(
    pick_symbols,
    "Open the document symbol picker (<Space>s)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::DocumentSymbols);
    }
);

command!(
    pick_workspace_symbols,
    "Open the workspace symbol picker (<Space>S)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::WorkspaceSymbols);
    }
);

command!(
    pick_diagnostics,
    "Open the diagnostics picker (<Space>d)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::Diagnostics);
    }
);

command!(
    pick_commands,
    "Open the ex-command picker (<Space>:)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::ExCommands);
    }
);

command!(pick_jumplist, "Open the jumplist picker (<Space>j)", |cx| {
    cx.editor.picker_request = Some(PickerRequest::Jumplist);
});

command!(
    pick_recent,
    "Open the recent-files picker (<Space>o)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::Recent);
    }
);

command!(pick_undo, "Open the undo tree picker (<Space>u)", |cx| {
    cx.editor.picker_request = Some(PickerRequest::UndoTree);
});

command!(
    pick_grep,
    "Search the project for text, live in a picker (<Space>/, <Space>g)",
    |cx| {
        cx.editor.picker_request = Some(PickerRequest::Grep(String::new()));
    }
);

/// Ex commands for opening fuzzy pickers.
pub static EX_PICKER_COMMANDS: [ExCommand; 6] = [
    ExCommand {
        name: "find-file",
        abbrev: "find-file",
        aliases: &["Files", "file-picker"],
        doc: "Open the file fuzzy picker",
        bang: false,
        takes_args: false,
        run: ex_find_file,
    },
    ExCommand {
        name: "buffer-picker",
        abbrev: "buffer-picker",
        aliases: &["Buffers"],
        doc: "Open the buffer fuzzy picker",
        bang: false,
        takes_args: false,
        run: ex_buffer_picker,
    },
    ExCommand {
        name: "symbols",
        abbrev: "symbols",
        aliases: &["symbol-picker"],
        doc: "Open the document symbol picker",
        bang: false,
        takes_args: false,
        run: ex_symbols,
    },
    ExCommand {
        name: "grep",
        abbrev: "gr",
        aliases: &["Grep", "global-search"],
        doc: "Search the project for text in a live picker: :grep [text]",
        bang: false,
        takes_args: true,
        run: ex_grep,
    },
    ExCommand {
        name: "recent",
        abbrev: "recent",
        aliases: &["oldfiles"],
        doc: "Open the recent-files picker",
        bang: false,
        takes_args: false,
        run: ex_recent,
    },
    ExCommand {
        name: "undo",
        abbrev: "undo",
        aliases: &["undotree"],
        doc: "Open the undo tree picker: preview and go to any text state",
        bang: false,
        takes_args: false,
        run: ex_undo,
    },
];

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_find_file(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::Files);
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_buffer_picker(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::Buffers);
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_symbols(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::DocumentSymbols);
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_grep(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let pattern = args.args.trim().to_string();
    editor.picker_request = Some(PickerRequest::Grep(pattern));
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_undo(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::UndoTree);
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "matches ExFn signature")]
fn ex_recent(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.picker_request = Some(PickerRequest::Recent);
    Ok(())
}
