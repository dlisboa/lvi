//! Ex commands for files and quitting: `:w :q :wq :x :e :qa`.

use std::path::PathBuf;

use super::{ExArgs, ExCommand};
use crate::editor::Editor;

/// The message for a quit with unsaved changes.
const E37: &str = "E37: No write since last change (add ! to override)";

/// The commands of this module, in match order.
pub static COMMANDS: [ExCommand; 6] = [
    ExCommand {
        name: "write",
        abbrev: "w",
        aliases: &[],
        doc: "Write the buffer to its file, or to the given file",
        bang: true,
        takes_args: true,
        run: write,
    },
    ExCommand {
        name: "wq",
        abbrev: "wq",
        aliases: &["write-quit"],
        doc: "Write the buffer, then quit",
        bang: true,
        takes_args: true,
        run: write_quit,
    },
    ExCommand {
        name: "xit",
        abbrev: "x",
        aliases: &["exit", "write-quit-if-modified"],
        doc: "Write the buffer if it is modified, then quit",
        bang: true,
        takes_args: true,
        run: xit,
    },
    ExCommand {
        name: "quit",
        abbrev: "q",
        aliases: &[],
        doc: "Quit; refuse if the buffer has unsaved changes, unless !",
        bang: true,
        takes_args: false,
        run: quit,
    },
    ExCommand {
        name: "qall",
        abbrev: "qa",
        aliases: &["quit-all"],
        doc: "Quit; refuse if any buffer has unsaved changes, unless !",
        bang: true,
        takes_args: false,
        run: quit_all,
    },
    ExCommand {
        name: "edit",
        abbrev: "e",
        aliases: &["open"],
        doc: "Open a file; without a file, reload the current file",
        bang: true,
        takes_args: true,
        run: edit,
    },
];

fn write(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let path = (!args.args.is_empty()).then(|| expand_path(&args.args));
    let message = editor.current_mut().1.save(path.as_deref(), args.bang)?;
    editor.set_info(message);
    Ok(())
}

fn write_quit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    write(editor, args)?;
    quit_window(editor, true)
}

fn xit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if editor.current().1.is_modified() || !args.args.is_empty() {
        write(editor, args)?;
    }
    quit_window(editor, true)
}

fn quit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    quit_window(editor, args.bang)
}

/// Close the focused window, or quit if it is the last one. Quitting
/// refuses while any buffer has unsaved changes, unless `force`.
fn quit_window(editor: &mut Editor, force: bool) -> Result<(), String> {
    if editor.close_focused() {
        return Ok(());
    }
    if editor.any_modified() && !force {
        return Err(E37.to_string());
    }
    editor.should_quit = true;
    Ok(())
}

fn quit_all(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if editor.any_modified() && !args.bang {
        return Err(E37.to_string());
    }
    editor.should_quit = true;
    Ok(())
}

/// `:e file` shows a file in the window; the old buffer stays loaded, as
/// in Neovim (`hidden` is on). `:e` alone reloads the current file: it
/// refuses to drop unsaved changes, unless `!`.
fn edit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if args.args.is_empty() {
        if editor.current().1.is_modified() && !args.bang {
            return Err(E37.to_string());
        }
        let id = editor.current().1.id;
        let message = editor.reload(id)?;
        editor.set_info(message);
        return Ok(());
    }
    if args.args.trim() == "#" {
        return super::buffers::alternate(editor, args);
    }
    let message = editor.open_path(&expand_path(&args.args))?;
    editor.set_info(message);
    Ok(())
}

/// Expand a leading `~/` to the home directory.
pub fn expand_path(arg: &str) -> PathBuf {
    match (arg.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(arg),
    }
}
