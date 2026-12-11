//! Simple edit commands: `x X D C Y s r p P J u <C-r>`.
//!
//! Most of them are short forms of an operator with a motion, as in vi:
//! `x` is `dl`, `D` is `d$`, `s` is `cl`.

use super::operators::{operate, operate_lines};
use super::{Context, Operator, first_non_blank_at};
use crate::command;
use crate::core::changeset::ChangeSet;
use crate::core::cursor::Cursor;
use crate::core::motion::Motion;
use crate::core::position::{clamp_normal, last_line, line_end_char, line_len_no_eol};
use crate::editor::Editor;
use crate::editor::mode::Mode;

command!(delete_char, "Delete the char under the cursor (dl)", |cx| {
    operate(cx.editor, Operator::Delete, Motion::Right, cx.count);
});

command!(
    delete_char_before,
    "Delete the char before the cursor (dh)",
    |cx| {
        operate(cx.editor, Operator::Delete, Motion::Left, cx.count);
    }
);

command!(delete_to_eol, "Delete to the end of the line (d$)", |cx| {
    operate(cx.editor, Operator::Delete, Motion::LineEnd, cx.count);
});

command!(change_to_eol, "Change to the end of the line (c$)", |cx| {
    if !operate(cx.editor, Operator::Change, Motion::LineEnd, cx.count) {
        start_insert(cx.editor);
    }
});

command!(yank_line, "Yank whole lines (yy)", |cx| {
    operate_lines(cx.editor, Operator::Yank, cx.count);
});

command!(
    substitute_char,
    "Delete the char under the cursor and insert (cl)",
    |cx| {
        if !operate(cx.editor, Operator::Change, Motion::Right, cx.count) {
            start_insert(cx.editor);
        }
    }
);

command!(
    replace_char,
    "Replace the char under the cursor with the next typed char",
    |cx| {
        if let Some(c) = cx.char_arg {
            replace(cx.editor, c, cx.count_or(1));
        }
    }
);

command!(
    paste_after,
    "Paste after the cursor, or below the line for lines",
    |cx| {
        paste(cx, true);
    }
);

command!(
    paste_before,
    "Paste before the cursor, or above the line for lines",
    |cx| {
        paste(cx, false);
    }
);

command!(
    join_lines,
    "Join the line below to this line, with one space",
    |cx| {
        join(cx.editor, cx.count_or(2).max(2) - 1, false);
    }
);

command!(undo, "Undo the last change", |cx| {
    history_steps(cx.editor, cx.count_or(1), true);
});

command!(redo, "Redo the last undone change", |cx| {
    history_steps(cx.editor, cx.count_or(1), false);
});

/// Start insert mode in a new undo step, with no change before it.
fn start_insert(editor: &mut Editor) {
    let (view, doc) = editor.current_mut();
    doc.history.begin_step(&view.cursors);
    editor.mode = Mode::Insert;
}

/// `r{c}`: replace `count` chars from the cursor. Fail if the line has
/// fewer chars after the cursor.
fn replace(editor: &mut Editor, c: char, count: usize) {
    let (view, doc) = editor.current_mut();
    let text = &doc.text;
    let pos = view.cursors.primary().pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    if pos + count > line_end_char(text, line) {
        return;
    }
    let cs = ChangeSet::replace(
        text.len_chars(),
        pos..pos + count,
        &c.to_string().repeat(count),
    );
    doc.apply(cs, &mut view.cursors);
    *view.cursors.primary_mut() = Cursor::at(pos + count - 1);
}

/// `p` and `P`.
fn paste(cx: &mut Context, after: bool) {
    let Some(yank) = cx.editor.registers.get(cx.register) else {
        return;
    };
    let text = yank.text.repeat(cx.count_or(1));
    if text.is_empty() {
        return;
    }
    if yank.linewise {
        paste_lines(cx.editor, &text, after);
    } else {
        paste_chars(cx.editor, &text, after);
    }
}

/// Paste text in the line, after or at the cursor. The cursor goes to the
/// last pasted char.
fn paste_chars(editor: &mut Editor, s: &str, after: bool) {
    let (view, doc) = editor.current_mut();
    let text = &doc.text;
    let pos = view.cursors.primary().pos.min(text.len_chars());
    let line = text.char_to_line(pos).min(last_line(text));
    let step = usize::from(after && line_len_no_eol(text, line) > 0);
    let at = (pos + step).min(line_end_char(text, line));
    doc.apply(
        ChangeSet::insert(text.len_chars(), at, s),
        &mut view.cursors,
    );
    let end = at + s.chars().count() - 1;
    *view.cursors.primary_mut() = Cursor::at(clamp_normal(&doc.text, end));
}

/// Paste whole lines below (`after`) or above the cursor line. The cursor
/// goes to the first non-blank char of the first pasted line.
fn paste_lines(editor: &mut Editor, s: &str, after: bool) {
    let (view, doc) = editor.current_mut();
    let text = &doc.text;
    let len = text.len_chars();
    let line = text
        .char_to_line(view.cursors.primary().pos.min(len))
        .min(last_line(text));
    let (at, new_line) = match (after, line + 1 < text.len_lines()) {
        (true, true) => (text.line_to_char(line + 1), line + 1),
        (true, false) => (len, line + 1),
        (false, _) => (text.line_to_char(line), line),
    };
    let insert = if at == len && len > 0 && text.char(len - 1) != '\n' {
        format!("\n{}", s.strip_suffix('\n').unwrap_or(s))
    } else {
        s.to_string()
    };
    doc.apply(ChangeSet::insert(len, at, &insert), &mut view.cursors);
    let new_line = new_line.min(last_line(&doc.text));
    let pos = first_non_blank_at(&doc.text, doc.text.line_to_char(new_line));
    *view.cursors.primary_mut() = Cursor::at(pos);
}

/// `J` (or `gJ` if `raw`): join `joins` times, in one undo step. Fail on
/// the last line.
fn join(editor: &mut Editor, joins: usize, raw: bool) {
    let (view, doc) = editor.current_mut();
    let line = doc
        .text
        .char_to_line(view.cursors.primary().pos.min(doc.text.len_chars()));
    let joins = joins.min(last_line(&doc.text).saturating_sub(line));
    if joins == 0 {
        return;
    }
    doc.history.begin_step(&view.cursors);
    let mut at = 0;
    for _ in 0..joins {
        let (start, end, sep) = if raw {
            let eol = line_end_char(&doc.text, line);
            (eol, eol + 1, "")
        } else {
            join_edit(&doc.text, line)
        };
        doc.apply(
            ChangeSet::replace(doc.text.len_chars(), start..end, sep),
            &mut view.cursors,
        );
        at = start;
    }
    *view.cursors.primary_mut() = Cursor::at(clamp_normal(&doc.text, at));
    doc.history.end_step(&view.cursors);
}

/// The edit that joins `line` with the next line: replace the line break
/// and the indent of the next line with one space. No space if the next
/// line is empty or starts with `)`, or if this line ends with a space.
fn join_edit(text: &ropey::Rope, line: usize) -> (usize, usize, &'static str) {
    let eol = line_end_char(text, line);
    let next = eol + 1;
    let indent = text
        .line(line + 1)
        .chars()
        .take_while(|&c| c == ' ' || c == '\t')
        .count();
    let rest_empty = line_len_no_eol(text, line + 1) == indent;
    let next_char = text.get_char(next + indent);
    let ends_with_space = eol > text.line_to_char(line) && text.char(eol - 1) == ' ';
    let sep = if rest_empty || next_char == Some(')') || ends_with_space {
        ""
    } else {
        " "
    };
    (eol, next + indent, sep)
}

/// Undo (`backward = true`) or redo up to `count` steps.
fn history_steps(editor: &mut Editor, count: usize, backward: bool) {
    let mut done = 0;
    let (view, doc) = editor.current_mut();
    for _ in 0..count {
        let cursors = if backward {
            doc.history.undo(&mut doc.text)
        } else {
            doc.history.redo(&mut doc.text)
        };
        let Some(mut cursors) = cursors else { break };
        for cursor in cursors.iter_mut() {
            cursor.pos = clamp_normal(&doc.text, cursor.pos);
        }
        view.cursors = cursors;
        done += 1;
    }
    if done == 0 {
        editor.set_error(if backward {
            "Already at oldest change"
        } else {
            "Already at newest change"
        });
    }
}

/// `<C-a>` and `<C-x>`: find the number under or after the cursor on the
/// line (decimal, with an optional `-`, or hex with `0x`), add `delta`,
/// and put the cursor on its last digit.
fn add_to_number(editor: &mut Editor, delta: i128) {
    let (view, doc) = editor.current_mut();
    let text = &doc.text;
    let pos = view.cursors.primary().pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let start = text.line_to_char(line);
    let chars: Vec<char> = text
        .line(line)
        .chars()
        .take(line_len_no_eol(text, line))
        .collect();
    let Some((from, to, new)) = number_edit(&chars, pos - start, delta) else {
        editor.failed = true;
        return;
    };
    let cs = ChangeSet::replace(text.len_chars(), start + from..start + to, &new);
    doc.apply(cs, &mut view.cursors);
    *view.cursors.primary_mut() = Cursor::at(start + from + new.chars().count() - 1);
}

/// The number at or after `col` in `chars`: its range and the new text.
fn number_edit(chars: &[char], col: usize, delta: i128) -> Option<(usize, usize, String)> {
    let mut s = (col..chars.len()).find(|&i| chars[i].is_ascii_digit())?;
    while s > 0 && chars[s - 1].is_ascii_alphanumeric() && chars[s - 1] != 'x' {
        s -= 1;
    }
    let hex = chars.get(s) == Some(&'0')
        && matches!(chars.get(s + 1), Some('x' | 'X'))
        && chars.get(s + 2).is_some_and(char::is_ascii_hexdigit);
    if hex {
        let e = (s + 2..chars.len())
            .find(|&i| !chars[i].is_ascii_hexdigit())
            .unwrap_or(chars.len());
        let value = i128::from_str_radix(&chars[s + 2..e].iter().collect::<String>(), 16).ok()?;
        return Some((s, e, format!("0x{:x}", value.saturating_add(delta).max(0))));
    }
    let e = (s..chars.len())
        .find(|&i| !chars[i].is_ascii_digit())
        .unwrap_or(chars.len());
    let negative = s > 0 && chars[s - 1] == '-';
    let from = if negative { s - 1 } else { s };
    let value: i128 = chars[from..e].iter().collect::<String>().parse().ok()?;
    Some((from, e, value.saturating_add(delta).to_string()))
}

command!(
    join_lines_raw,
    "Join the line below to this line, with no space change (gJ)",
    |cx| {
        join(cx.editor, cx.count_or(2).max(2) - 1, true);
    }
);

command!(
    toggle_case_char,
    "Toggle the case of the char under the cursor and move right (~)",
    |cx| {
        let (view, doc) = cx.editor.current_mut();
        let pos = view.cursors.primary().pos.min(doc.text.len_chars());
        let end =
            (pos + cx.count.unwrap_or(1)).min(line_end_char(&doc.text, doc.text.char_to_line(pos)));
        if pos < end {
            let new =
                crate::core::case::change_case(&doc.text.slice(pos..end).to_string(), false, false);
            doc.apply(
                ChangeSet::replace(doc.text.len_chars(), pos..end, &new),
                &mut view.cursors,
            );
            *view.cursors.primary_mut() = Cursor::at(clamp_normal(&doc.text, end));
        }
    }
);

command!(
    increment,
    "Add the count to the number at or after the cursor (<C-a>)",
    |cx| {
        add_to_number(cx.editor, i128::try_from(cx.count_or(1)).unwrap_or(1));
    }
);

command!(
    decrement,
    "Subtract the count from the number at or after the cursor (<C-x>)",
    |cx| {
        add_to_number(cx.editor, -i128::try_from(cx.count_or(1)).unwrap_or(1));
    }
);

command!(
    insert_at_last_insert,
    "Insert where the last insert ended (gi)",
    |cx| {
        if let Some(pos) = cx.editor.last_insert_pos {
            let (view, doc) = cx.editor.current_mut();
            *view.cursors.primary_mut() = Cursor::at(pos.min(doc.text.len_chars()));
        }
        super::insert::begin_insert(cx.editor, cx.count_or(1), String::new());
    }
);

command!(
    show_char_code,
    "Show the code of the char under the cursor (ga)",
    |cx| {
        let (view, doc) = cx.editor.current();
        let Some(c) = doc
            .text
            .get_char(view.cursors.primary().pos)
            .filter(|&c| c != '\n')
        else {
            cx.editor.set_info("NUL");
            return;
        };
        let code = u32::from(c);
        cx.editor
            .set_info(format!("<{c}> {code}, Hex {code:02x}, Oct {code:o}"));
    }
);
