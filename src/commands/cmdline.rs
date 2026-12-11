//! The command line: the `:`, `/` and `?` prompt on the last row.
//!
//! `open` starts command-line mode with a prefix. `handle_key` edits the
//! line and returns what the app must do next. `<BS>` on an empty line
//! and `<Esc>` cancel. `<CR>` submits the text.

use crate::command;
use crate::editor::Editor;
use crate::editor::message::CmdLine;
use crate::editor::mode::Mode;
use crate::input::key::{KeyCode, KeyEvent, Mods};

command!(
    open_ex,
    "Open the command line for an ex command (:)",
    |cx| {
        open(cx.editor, ':');
    }
);

/// What the app does after a key in command-line mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Keep editing.
    Continue,
    /// Leave command-line mode without a command.
    Cancel,
    /// Run the line: the prefix and the text.
    Submit(char, String),
}

/// Start command-line mode with `prefix` (`:`, `/` or `?`).
pub fn open(editor: &mut Editor, prefix: char) {
    editor.cmdline = CmdLine {
        prefix,
        text: String::new(),
        cursor: 0,
    };
    editor.mode = Mode::Command;
    editor.message = None;
}

/// Edit the command line with one key.
pub fn handle_key(editor: &mut Editor, key: KeyEvent) -> Outcome {
    let line = &mut editor.cmdline;
    match (key.code, key.mods) {
        (KeyCode::Esc, _) => Outcome::Cancel,
        (KeyCode::Enter, _) => Outcome::Submit(line.prefix, line.text.clone()),
        (KeyCode::Backspace, _) if line.text.is_empty() => Outcome::Cancel,
        (KeyCode::Backspace, _) => {
            if line.cursor > 0 {
                line.cursor -= 1;
                remove_char(line, line.cursor);
            }
            Outcome::Continue
        }
        (KeyCode::Char('u'), Mods::CTRL) => {
            let rest: String = line.text.chars().skip(line.cursor).collect();
            line.text = rest;
            line.cursor = 0;
            Outcome::Continue
        }
        (KeyCode::Left, _) => {
            line.cursor = line.cursor.saturating_sub(1);
            Outcome::Continue
        }
        (KeyCode::Right, _) => {
            line.cursor = (line.cursor + 1).min(line.text.chars().count());
            Outcome::Continue
        }
        _ => {
            if let Some(c) = key.plain_char() {
                insert_char(line, c);
            }
            Outcome::Continue
        }
    }
}

fn insert_char(line: &mut CmdLine, c: char) {
    let byte = byte_index(&line.text, line.cursor);
    line.text.insert(byte, c);
    line.cursor += 1;
}

fn remove_char(line: &mut CmdLine, at: usize) {
    let byte = byte_index(&line.text, at);
    line.text.remove(byte);
}

/// The byte index of char `at` in `s`.
fn byte_index(s: &str, at: usize) -> usize {
    s.char_indices().nth(at).map_or(s.len(), |(i, _)| i)
}
