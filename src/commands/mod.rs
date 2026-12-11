//! Commands: the functions that keys run.
//!
//! A `Command` is a named function with a one-line doc. Key bindings
//! point to commands (`&normal::collapse_cursors`), so a wrong name in
//! `user_config.rs` is a compile error. The docs generator (Task 1.12)
//! lists `ALL` with each doc.
//!
//! `execute` runs one `Resolved` command from `input::pending`:
//!
//! ```text
//! Resolution::Command(c)            → (c.run)(&mut Context)
//! Resolution::Motion(m)             → motions::move_cursors
//! Resolution::OperatorMotion(op, m) → operators::operate
//! Resolution::OperatorLine(op)      → operators::operate_lines
//! ```

pub mod cmdline;
pub mod edit;
pub mod ex;
pub mod insert;
pub mod motions;
pub mod normal;
pub mod operators;
pub mod scroll;
pub mod search;
pub mod visual;

use ropey::Rope;

use crate::core::motion::MotionCtx;
use crate::core::position::last_line;
use crate::editor::Editor;
use crate::input::pending::{Resolution, Resolved};

/// The state that a command gets.
#[derive(Debug)]
pub struct Context<'a> {
    /// The editor.
    pub editor: &'a mut Editor,
    /// The count, or `None` if the user typed none.
    pub count: Option<usize>,
    /// The register from `"r`, if any.
    pub register: Option<char>,
    /// The char argument, for commands such as `r{c}`.
    pub char_arg: Option<char>,
}

impl Context<'_> {
    /// The count, or `default` if the user typed none.
    pub fn count_or(&self, default: usize) -> usize {
        self.count.unwrap_or(default)
    }
}

/// The signature of a command function.
pub type CommandFn = fn(&mut Context);

/// A named command. Declare one with `command!`.
#[derive(Debug)]
pub struct Command {
    /// The name, as in the source code.
    pub name: &'static str,
    /// A one-line description, for which-key and the reference docs.
    pub doc: &'static str,
    /// The function.
    pub run: CommandFn,
}

impl PartialEq for Command {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Command {}

/// Declare a command:
///
/// ```ignore
/// command!(collapse_cursors, "Keep only the primary cursor", |cx| { … });
/// ```
///
/// This defines `pub static collapse_cursors: Command`. The name is lower
/// case, so that key bindings read as `&normal::collapse_cursors`.
#[macro_export]
macro_rules! command {
    ($name:ident, $doc:literal, |$cx:ident| $body:block) => {
        #[doc = $doc]
        #[allow(non_upper_case_globals)]
        pub static $name: $crate::commands::Command = $crate::commands::Command {
            name: stringify!($name),
            doc: $doc,
            run: {
                fn run($cx: &mut $crate::commands::Context) $body
                run
            },
        };
    };
}

/// An operator: it acts on the text that a motion covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    /// `d`
    Delete,
    /// `c`
    Change,
    /// `y`
    Yank,
    /// `gu`, visual `u`
    Lower,
    /// `gU`, visual `U`
    Upper,
    /// `g~`, visual `~`
    ToggleCase,
}

/// All commands, for the generated reference docs.
pub static ALL: &[&Command] = &[
    &normal::collapse_cursors,
    &normal::dot_repeat,
    &normal::record_macro,
    &normal::play_macro,
    &insert::insert_before,
    &insert::insert_after,
    &insert::insert_line_start,
    &insert::insert_line_end,
    &insert::open_below,
    &insert::open_above,
    &insert::insert_newline,
    &insert::delete_backward,
    &insert::delete_forward,
    &insert::insert_tab,
    &insert::delete_word_backward,
    &insert::delete_to_line_start,
    &insert::move_left,
    &insert::move_right,
    &insert::move_up,
    &insert::move_down,
    &insert::move_line_start,
    &insert::move_line_end,
    &scroll::scroll_half_down,
    &scroll::scroll_half_up,
    &scroll::scroll_page_down,
    &scroll::scroll_page_up,
    &scroll::scroll_line_down,
    &scroll::scroll_line_up,
    &scroll::scroll_cursor_center,
    &scroll::scroll_cursor_top,
    &scroll::scroll_cursor_bottom,
    &search::search_next,
    &search::search_prev,
    &cmdline::open_ex,
    &visual::visual_char,
    &visual::visual_line,
    &visual::visual_block,
    &visual::visual_exit,
    &visual::visual_swap_ends,
    &visual::reselect,
    &visual::visual_delete,
    &visual::visual_yank,
    &visual::visual_change,
    &visual::visual_lower,
    &visual::visual_upper,
    &visual::visual_toggle_case,
    &visual::visual_replace,
    &visual::visual_join,
    &visual::visual_paste,
    &visual::block_insert,
    &visual::block_append,
    &edit::delete_char,
    &edit::delete_char_before,
    &edit::delete_to_eol,
    &edit::change_to_eol,
    &edit::yank_line,
    &edit::substitute_char,
    &edit::replace_char,
    &edit::paste_after,
    &edit::paste_before,
    &edit::join_lines,
    &edit::undo,
    &edit::redo,
];

/// Run a resolved command on the editor. It sets `Editor::register` to
/// the command's register and clears `Editor::failed` first.
pub fn execute(editor: &mut Editor, resolved: Resolved) {
    editor.register = resolved.register;
    editor.failed = false;
    run_resolved(editor, resolved);
    editor.register = None;
}

fn run_resolved(editor: &mut Editor, resolved: Resolved) {
    match resolved.what {
        Resolution::Command(command) => {
            let mut cx = Context {
                editor,
                count: resolved.count,
                register: resolved.register,
                char_arg: resolved.char_arg,
            };
            (command.run)(&mut cx);
        }
        Resolution::Motion(motion) => motions::move_cursors(editor, motion, resolved.count),
        Resolution::OperatorMotion(op, motion) => {
            operators::operate(editor, op, motion, resolved.count);
        }
        Resolution::OperatorLine(op) => operators::operate_lines(editor, op, resolved.count),
        Resolution::OperatorObject(op, obj, inner) => {
            operators::operate_object(editor, op, obj, inner, resolved.count);
        }
        Resolution::SelectObject(obj, inner) => {
            visual::select_object(editor, obj, inner, resolved.count);
        }
        Resolution::Search { .. } => cmdline::open(editor, '/'),
    }
}

/// The first non-blank char of the line that holds `pos`. A position past
/// the last visible line uses the last visible line.
pub fn first_non_blank_at(text: &Rope, pos: usize) -> usize {
    let line = text
        .char_to_line(pos.min(text.len_chars()))
        .min(last_line(text));
    crate::core::motion::apply_motion(
        text,
        &crate::core::cursor::Cursor::at(text.line_to_char(line)),
        crate::core::motion::Motion::FirstNonBlank,
        None,
        &crate::core::motion::MotionCtx::default(),
    )
    .map_or(text.line_to_char(line), |r| r.pos)
}

/// A copy of the last search, as `(needle, forward)`. A `MotionCtx`
/// borrows it while a command changes the editor.
pub fn search_copy(editor: &Editor) -> Option<(String, bool)> {
    editor
        .search
        .as_ref()
        .map(|s| (s.needle.clone(), s.forward))
}

/// The motion context for `editor`, with the search copy from `search_copy`.
pub fn motion_ctx<'a>(editor: &Editor, search: &'a Option<(String, bool)>) -> MotionCtx<'a> {
    MotionCtx {
        tab_width: editor.config.options.tab_width,
        last_find: editor.last_find,
        search: search
            .as_ref()
            .map(|(needle, forward)| (needle.as_str(), *forward)),
    }
}
