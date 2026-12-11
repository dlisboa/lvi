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
    editor.should_quit = true;
    Ok(())
}

fn xit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if editor.current().1.is_modified() || !args.args.is_empty() {
        write(editor, args)?;
    }
    editor.should_quit = true;
    Ok(())
}

fn quit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if editor.current().1.is_modified() && !args.bang {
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

/// `:e file` opens a file; `:e` alone reloads the current file. Both
/// refuse to drop unsaved changes, unless `!`.
fn edit(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if editor.current().1.is_modified() && !args.bang {
        return Err(E37.to_string());
    }
    let path = if args.args.is_empty() {
        editor.current().1.path.clone().ok_or("E32: No file name")?
    } else {
        expand_path(&args.args)
    };
    let message = editor.open_path(&path)?;
    editor.set_info(message);
    Ok(())
}

/// Expand a leading `~/` to the home directory.
fn expand_path(arg: &str) -> PathBuf {
    match (arg.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(arg),
    }
}
