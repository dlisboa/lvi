//! Ex commands: the `:` command line.
//!
//! Each command has a vi name, a minimum abbreviation and readable aliases
//! (ADR 0005). `find` matches a typed name:
//!
//! 1. the name is equal to an alias, or
//! 2. `abbrev` is a prefix of the typed name, and the typed name is a
//!    prefix of `name`.
//!
//! So `:w`, `:wri`, `:write` all match `write`, and `:write-quit` matches
//! `wq`. `execute` parses a line, finds the command and runs it. Errors are
//! messages for the user.

pub mod files;
pub mod parser;

use crate::commands::first_non_blank_at;
use crate::core::cursor::Cursor;
use crate::editor::Editor;
use parser::{ParsedEx, parse};

/// The arguments of one ex command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExArgs {
    /// True if the user typed `!` after the name.
    pub bang: bool,
    /// The text after the name.
    pub args: String,
}

/// The signature of an ex command. An error is a message for the user.
pub type ExFn = fn(&mut Editor, &ExArgs) -> Result<(), String>;

/// One ex command. See the module doc for the matching rule.
#[derive(Debug, Clone, Copy)]
pub struct ExCommand {
    /// The vi name.
    pub name: &'static str,
    /// The shortest accepted prefix of `name`.
    pub abbrev: &'static str,
    /// Readable names, as in Helix.
    pub aliases: &'static [&'static str],
    /// A one-line description, for completion and the reference docs.
    pub doc: &'static str,
    /// True if the command accepts `!`.
    pub bang: bool,
    /// True if the command accepts arguments.
    pub takes_args: bool,
    /// The function.
    pub run: ExFn,
}

/// All ex commands. `docs/reference/ex-commands.md` is generated from it.
pub static EX_COMMANDS: &[ExCommand] = &[
    files::COMMANDS[0],
    files::COMMANDS[1],
    files::COMMANDS[2],
    files::COMMANDS[3],
    files::COMMANDS[4],
    files::COMMANDS[5],
    ExCommand {
        name: "nohlsearch",
        abbrev: "noh",
        aliases: &["clear-search-highlight"],
        doc: "Hide the search highlight until the next search",
        bang: false,
        takes_args: false,
        run: nohlsearch,
    },
];

#[expect(
    clippy::unnecessary_wraps,
    reason = "every ex command has the ExFn signature"
)]
fn nohlsearch(editor: &mut Editor, _args: &ExArgs) -> Result<(), String> {
    editor.hlsearch = false;
    Ok(())
}

/// The command that `name` selects, if any.
pub fn find(name: &str) -> Option<&'static ExCommand> {
    if name.is_empty() {
        return None;
    }
    EX_COMMANDS.iter().find(|c| {
        c.aliases.contains(&name) || (name.starts_with(c.abbrev) && c.name.starts_with(name))
    })
}

/// Run one ex command line. Errors go to the message line.
pub fn execute(editor: &mut Editor, line: &str) {
    if let Err(message) = run(editor, &parse(line)) {
        editor.set_error(message);
    }
}

fn run(editor: &mut Editor, parsed: &ParsedEx) -> Result<(), String> {
    if parsed.name.is_empty() && !parsed.range_text.is_empty() {
        goto_line(editor, &parsed.range_text);
        return Ok(());
    }
    if parsed.name.is_empty() {
        return Ok(());
    }
    let command = find(&parsed.name)
        .ok_or_else(|| format!("E492: Not an editor command: {}", parsed.name))?;
    if parsed.bang && !command.bang {
        return Err("E477: No ! allowed".to_string());
    }
    if !parsed.args.is_empty() && !command.takes_args {
        return Err("E488: Trailing characters".to_string());
    }
    (command.run)(
        editor,
        &ExArgs {
            bang: parsed.bang,
            args: parsed.args.clone(),
        },
    )
}

/// `:N`: go to line N (counted from 1), on its first non-blank char.
fn goto_line(editor: &mut Editor, number: &str) {
    let line = number.parse::<usize>().unwrap_or(1).saturating_sub(1);
    editor.push_jump();
    let (view, doc) = editor.current_mut();
    let line = line.min(crate::core::position::last_line(&doc.text));
    let pos = first_non_blank_at(&doc.text, doc.text.line_to_char(line));
    *view.cursors.primary_mut() = Cursor::at(pos);
}
