//! The editor state: documents, views, the mode and the message line.
//!
//! `Editor` holds all state that commands change. The UI reads it to draw
//! a frame. See `docs/architecture.md`.

pub mod document;
pub mod message;
pub mod mode;
pub mod register;
pub mod view;

use std::collections::BTreeMap;

use crate::config::Config;
use crate::core::motion::CharSearch;
use crate::core::rect::Rect;
use crate::core::search::Pattern;
use document::{DocId, Document};
use message::{CmdLine, Level, Message};
use mode::Mode;
use register::Registers;
use view::{View, ViewId};

/// The text typed in one insert session, for a count: `3ihi<Esc>`
/// inserts `hi` two more times on `<Esc>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InsertSession {
    /// The count of the command that started insert mode.
    pub count: usize,
    /// Text to insert before each repeat: a line break and the indent for
    /// `o` and `O`, else empty.
    pub repeat_prefix: String,
    /// The text typed in this session.
    pub typed: String,
    /// Keep only the primary cursor after the session (block `I` and `A`).
    pub collapse_on_exit: bool,
}

/// The last `/` or `?` search, for `n`, `N` and the highlight.
#[derive(Debug, Clone)]
pub struct SearchState {
    /// The compiled pattern. `Pattern::source` is the text as typed.
    pub pattern: Pattern,
    /// True for `/`, false for `?`.
    pub forward: bool,
}

/// The last visual selection, for `gv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastVisual {
    /// The visual mode.
    pub kind: mode::VisualKind,
    /// The anchor.
    pub anchor: usize,
    /// The head.
    pub head: usize,
}

/// The last `:s`, for `:s`, `:&`, `:&&` and `&`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstituteState {
    /// The pattern as typed.
    pub source: String,
    /// The replacement template.
    pub replacement: String,
    /// The flags.
    pub flags: crate::commands::ex::substitute::SubFlags,
}

/// A `:s///c` in progress: the planned edits and the answers so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmState {
    /// One edit per match, in text order.
    pub edits: Vec<crate::core::changeset::Edit>,
    /// The match that the question is about.
    pub index: usize,
    /// The answer for each match: true to replace it.
    pub accepted: Vec<bool>,
}

/// Work that an ex command asks the app to do, because it needs to send
/// keys or run more ex commands (`:normal`, `:g`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExRequest {
    /// Run `keys` as normal-mode keys, on each line of `lines` (or at the
    /// cursor).
    Normal {
        /// The lines, or `None` for the cursor position.
        lines: Option<(usize, usize)>,
        /// The keys, in key notation.
        keys: String,
    },
    /// Run `command` on each line in `Document::tracked`, as one undo step.
    Global {
        /// The ex command.
        command: String,
    },
    /// Run a shell command in the real terminal (`:!cmd`), or an
    /// interactive shell (`:sh`, `None`).
    Shell {
        /// The command, or `None` for an interactive shell.
        command: Option<String>,
    },
}

/// All editor state.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags of the editor state"
)]
pub struct Editor {
    /// The open documents.
    pub docs: BTreeMap<DocId, Document>,
    /// The views. Phase 1 has one.
    pub views: BTreeMap<ViewId, View>,
    /// The view that has the focus.
    pub focus: ViewId,
    /// The current mode.
    pub mode: Mode,
    /// The message on the last row, if any.
    pub message: Option<Message>,
    /// The command line, used in `Mode::Command`.
    pub cmdline: CmdLine,
    /// The configuration.
    pub config: Config,
    /// The current insert session, for the count of `3ihi<Esc>`.
    pub insert: Option<InsertSession>,
    /// The last `/` or `?` search.
    pub search: Option<SearchState>,
    /// True if search matches are highlighted. `:noh` clears it; the next
    /// search sets it.
    pub hlsearch: bool,
    /// The pattern of a search that is still being typed (incremental
    /// search). The UI highlights it instead of the last search.
    pub search_preview: Option<Pattern>,
    /// The jumplist: positions before jumps, oldest first.
    pub jumps: Vec<usize>,
    /// The place in `jumps` for `<C-o>` and `<C-i>`. Equal to the length
    /// when no `<C-o>` is in progress.
    pub jump_index: usize,
    /// Where the last insert session ended, for `gi`.
    pub last_insert_pos: Option<usize>,
    /// The chars that replace mode overwrote, for `<BS>`. `None` for a char
    /// that replace mode added after the end of the line.
    pub replace_stack: Vec<Option<char>>,
    /// The last visual selection, for `gv`.
    pub last_visual: Option<LastVisual>,
    /// The last `:s`, for repeats.
    pub last_substitute: Option<SubstituteState>,
    /// The last replacement text, for `~` in a replacement.
    pub last_replacement: Option<String>,
    /// A `:s///c` that waits for answers.
    pub confirm: Option<ConfirmState>,
    /// Work for the app after an ex command.
    pub ex_requests: Vec<ExRequest>,
    /// True if `:!` can use the real terminal. False in tests and
    /// `--headless`: then `:!` captures the output.
    pub shell_interactive: bool,
    /// The registers for yank, delete and paste.
    pub registers: Registers,
    /// The register of the command that runs now (`"a` before it).
    pub register: Option<char>,
    /// The macro being recorded: the register, and the keys in notation.
    pub recording: Option<(char, String)>,
    /// Set when a motion or an operator fails. A macro stops then.
    pub failed: bool,
    /// The last `f t F T` search, for `;` and `,`.
    pub last_find: Option<CharSearch>,
    /// Set by `:q`. The event loop stops.
    pub should_quit: bool,
    last_id: u32,
}

impl Editor {
    /// An editor with one empty document in one view.
    pub fn new(config: Config) -> Self {
        let mut editor = Self {
            docs: BTreeMap::new(),
            views: BTreeMap::new(),
            focus: ViewId(0),
            mode: Mode::Normal,
            message: None,
            cmdline: CmdLine::default(),
            config,
            insert: None,
            search: None,
            hlsearch: true,
            search_preview: None,
            jumps: Vec::new(),
            jump_index: 0,
            last_insert_pos: None,
            replace_stack: Vec::new(),
            last_visual: None,
            last_substitute: None,
            last_replacement: None,
            confirm: None,
            ex_requests: Vec::new(),
            shell_interactive: false,
            registers: Registers::default(),
            register: None,
            recording: None,
            failed: false,
            last_find: None,
            should_quit: false,
            last_id: 0,
        };
        let doc = DocId(editor.next_id());
        editor.docs.insert(doc, Document::scratch(doc));
        editor.focus = ViewId(editor.next_id());
        editor
            .views
            .insert(editor.focus, View::new(editor.focus, doc));
        editor
    }

    /// An editor with one document that holds `text`. For tests.
    pub fn with_text(config: Config, text: &str) -> Self {
        let mut editor = Self::new(config);
        let id = editor.current().1.id;
        editor.docs.insert(id, Document::from_str(id, text));
        editor
    }

    fn next_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// The focused view and its document.
    ///
    /// # Panics
    ///
    /// Panics if the focused view or its document is missing. Each command
    /// keeps both, so this is a bug.
    pub fn current(&self) -> (&View, &Document) {
        let view = self
            .views
            .get(&self.focus)
            .expect("the focused view exists");
        (
            view,
            self.docs.get(&view.doc).expect("a view's document exists"),
        )
    }

    /// The focused view and its document, mutable.
    ///
    /// # Panics
    ///
    /// Panics if the focused view or its document is missing. Each command
    /// keeps both, so this is a bug.
    pub fn current_mut(&mut self) -> (&mut View, &mut Document) {
        let view = self
            .views
            .get_mut(&self.focus)
            .expect("the focused view exists");
        let doc = self
            .docs
            .get_mut(&view.doc)
            .expect("a view's document exists");
        (view, doc)
    }

    /// Show an information message.
    pub fn set_info(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            level: Level::Info,
        });
    }

    /// Show an error message.
    pub fn set_error(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            level: Level::Error,
        });
    }

    /// Replace the document of the focused view with the file at `path`.
    /// Return the message for the user.
    ///
    /// # Errors
    ///
    /// Returns the message of `Document::open`. The buffer does not change.
    ///
    /// # Panics
    ///
    /// Panics if the focused view is missing, which is a bug.
    pub fn open_path(&mut self, path: &std::path::Path) -> Result<String, String> {
        let id = self.current().1.id;
        let (doc, message) = Document::open(id, path)?;
        self.docs.insert(id, doc);
        let view = self
            .views
            .get_mut(&self.focus)
            .expect("the focused view exists");
        *view = View::new(view.id, id);
        Ok(message)
    }

    /// True if any document has changes that are not saved.
    pub fn any_modified(&self) -> bool {
        self.docs.values().any(Document::is_modified)
    }

    /// Add the primary cursor position to the jumplist, and set the mark
    /// `'` to it. Run this before a jump.
    pub fn push_jump(&mut self) {
        let (view, doc) = self.current_mut();
        let pos = view.cursors.primary().pos;
        doc.marks.insert('\'', pos);
        self.jumps.truncate(self.jump_index);
        self.jumps.push(pos);
        self.jump_index = self.jumps.len();
    }

    /// Leave insert mode: close the undo step of the insert session and
    /// move each cursor one char left, as vi does.
    pub fn exit_insert(&mut self) {
        self.last_insert_pos = Some(self.current().0.cursors.primary().pos);
        let (view, doc) = self.current_mut();
        doc.history.end_step(&view.cursors);
        for cursor in view.cursors.iter_mut() {
            let line_start = doc
                .text
                .line_to_char(doc.text.char_to_line(cursor.pos.min(doc.text.len_chars())));
            if cursor.pos > line_start {
                cursor.pos -= 1;
            }
            cursor.pos = crate::core::position::clamp_normal(&doc.text, cursor.pos);
            cursor.want_col = None;
        }
        self.mode = Mode::Normal;
    }

    /// Lay out the views for a screen of `w` × `h` cells and scroll the
    /// focused view to its cursor. Run this before each frame.
    ///
    /// The last row is the command line. The view gets the rest.
    pub fn prepare_frame(&mut self, w: u16, h: u16) {
        let views_area = Rect::new(0, 0, w, h).split_bottom(1).0;
        self.current_mut().0.area = views_area;
        self.scroll_focused();
    }

    /// Scroll the focused view to its cursor, in its current area. Motions
    /// that depend on the view (`H`, `M`, `L`) run this first, because the
    /// view otherwise scrolls only before the next frame.
    pub fn scroll_focused(&mut self) {
        let opts = self.config.options.clone();
        let (view, doc) = self.current_mut();
        let gutter = View::gutter_width(&doc.text, opts.number);
        view.scroll_to_cursor(&doc.text, opts.scrolloff, opts.tab_width, gutter);
    }
}
