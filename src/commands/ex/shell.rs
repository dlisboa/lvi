//! Shell commands: `:!cmd`, `:r !cmd`, `:r file`, `:{range}!filter`, and
//! `:sh cmd`.
//!
//! Commands run with `$SHELL -c` (`/bin/zsh` if `SHELL` is not set). In a
//! command, `%` is the path of the current file, shell-quoted; `\%` is a
//! literal `%`.
//!
//! In the real terminal (`Editor::shell_interactive`), `:!cmd` needs the
//! terminal: it pushes an `ExRequest::Shell`, and the app suspends the
//! editor while the command runs. Without a terminal (tests, `--headless`),
//! `:!cmd` captures the output into the message line. Filters and
//! `:r !cmd` always capture: they read the output.
//!
//! `:sh cmd` never needs the terminal. It pushes an
//! `ExRequest::ShellPopup`, and the app runs the command in a background
//! job and shows the output in a popup (`ui::shell_output`).

use std::io::Write;
use std::process::{Command, Stdio};

use super::{ExArgs, ExCommand};
use crate::core::changeset::ChangeSet;
use crate::core::cursor::Cursor;
use crate::core::position::{last_line, line_end_char};
use crate::editor::{Editor, ExRequest, root};

/// The commands of this module, in match order.
pub static COMMANDS: [ExCommand; 3] = [
    ExCommand {
        name: "!",
        abbrev: "!",
        aliases: &["shell-command"],
        doc: "Run a shell command; with a range, filter the lines through it",
        bang: false,
        takes_args: true,
        run: bang,
    },
    ExCommand {
        name: "read",
        abbrev: "r",
        aliases: &[],
        doc: "Insert a file, or the output of !cmd, below the cursor line",
        bang: false,
        takes_args: true,
        run: read,
    },
    ExCommand {
        name: "sh",
        abbrev: "sh",
        aliases: &[],
        doc: "Run a shell command; show its output in a popup",
        bang: false,
        takes_args: true,
        run: sh,
    },
];

/// The output of a captured command.
struct Output {
    stdout: String,
    stderr: String,
    ok: bool,
}

/// The shell for commands.
pub fn shell_program() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string())
}

/// Replace each `%` with the shell-quoted, absolute path of the current
/// file.
pub fn expand_percent(command: &str, editor: &Editor) -> String {
    let path = editor.current().1.path.as_ref().map(|p| {
        root::absolute(p, &root::working_dir())
            .display()
            .to_string()
    });
    let quoted = path.map_or_else(String::new, |p| format!("'{}'", p.replace('\'', "'\\''")));
    let mut out = String::new();
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'%') => out.push(chars.next().unwrap_or('%')),
            '%' => out.push_str(&quoted),
            c => out.push(c),
        }
    }
    out
}

/// Run `command` with `input` on stdin, and capture its output.
fn capture(command: &str, input: Option<&str>) -> Result<Output, String> {
    let mut child = Command::new(shell_program())
        .arg("-c")
        .arg(command)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("E282: Cannot run the shell: {e}"))?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        let _ = stdin.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    Ok(Output {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        ok: out.status.success(),
    })
}

/// `:!cmd` (run) or `:{range}!cmd` (filter).
fn bang(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let command = expand_percent(&args.args, editor);
    if let Some(range) = args.range {
        return filter(editor, range.start, range.end, &command);
    }
    if editor.shell_interactive {
        editor.ex_requests.push(ExRequest::Shell { command });
        return Ok(());
    }
    let out = capture(&command, None)?;
    let text = if out.stdout.trim().is_empty() {
        out.stderr
    } else {
        out.stdout
    };
    editor.set_info(text.trim_end().to_string());
    Ok(())
}

/// Replace lines `first..=last` with the output of `command`, which gets
/// the lines on stdin. On failure, the buffer does not change.
fn filter(editor: &mut Editor, first: usize, last: usize, command: &str) -> Result<(), String> {
    let text = &editor.current().1.text;
    let start = text.line_to_char(first);
    let end = if last + 1 < text.len_lines() {
        text.line_to_char(last + 1)
    } else {
        text.len_chars()
    };
    let mut input = text.slice(start..end).to_string();
    let had_newline = input.ends_with('\n');
    if !had_newline {
        input.push('\n');
    }
    let out = capture(command, Some(&input))?;
    if !out.ok {
        let reason = if out.stderr.trim().is_empty() {
            "shell returned an error".to_string()
        } else {
            out.stderr.trim().to_string()
        };
        return Err(format!("E485: {reason}"));
    }
    let mut output = out.stdout;
    if !had_newline && output.ends_with('\n') {
        output.pop();
    }
    let (view, doc) = editor.current_mut();
    doc.apply(
        ChangeSet::replace(doc.text.len_chars(), start..end, &output),
        &mut view.cursors,
    );
    *view.cursors.primary_mut() = Cursor::at(crate::commands::first_non_blank_at(&doc.text, start));
    Ok(())
}

/// `:r file` or `:r !cmd`: insert below the range end (or the cursor line).
fn read(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    let arg = args.args.trim();
    let content = match arg.strip_prefix('!') {
        Some(command) => {
            let command = expand_percent(command, editor);
            let out = capture(&command, None)?;
            if !out.ok && out.stdout.is_empty() {
                return Err(format!("E485: {}", out.stderr.trim()));
            }
            out.stdout
        }
        None if arg.is_empty() => return Err("E32: No file name".to_string()),
        None => {
            std::fs::read_to_string(arg).map_err(|e| format!("E484: Can't open file {arg}: {e}"))?
        }
    };
    let line = args.lines(editor).end;
    insert_below(editor, line, &content);
    Ok(())
}

/// Insert `content` as lines below `line`. The cursor goes to the first
/// inserted line.
fn insert_below(editor: &mut Editor, line: usize, content: &str) {
    if content.is_empty() {
        return;
    }
    let (view, doc) = editor.current_mut();
    let text = &doc.text;
    let line = line.min(last_line(text));
    let eol = line_end_char(text, line);
    let body = content.strip_suffix('\n').unwrap_or(content);
    doc.apply(
        ChangeSet::insert(text.len_chars(), eol, &format!("\n{body}")),
        &mut view.cursors,
    );
    let pos = doc.text.line_to_char(line + 1);
    *view.cursors.primary_mut() = Cursor::at(crate::commands::first_non_blank_at(&doc.text, pos));
}

/// `:sh cmd`: run `cmd` in the background, and show its output in a popup.
fn sh(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    if args.args.trim().is_empty() {
        return Err("E471: Argument required".to_string());
    }
    let command = expand_percent(args.args.trim(), editor);
    editor.ex_requests.push(ExRequest::ShellPopup { command });
    Ok(())
}
