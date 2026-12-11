//! The app: the event loop that connects input, commands and rendering.
//!
//! ```text
//!           ┌──────────── App::run ─────────────┐
//! Event ──▶ │ handle_event → Pending → execute  │ ──▶ Editor changes
//!           │ render: prepare_frame → ui::render │ ──▶ Backend::draw
//!           └────────────────────────────────────┘
//! ```
//!
//! `handle_event` and `render` are public, so the headless harness drives
//! the same code as the terminal. `docs/keypress-lifecycle.md` follows one
//! key through all of it.

use std::io;
use std::sync::mpsc::Receiver;

use crate::commands::{self, Operator, cmdline, insert, search};
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::editor::mode::Mode;
use crate::event::Event;
use crate::input::key::{KeyCode, KeyEvent};
use crate::input::keymap::{Action, Lookup};
use crate::input::pending::{Pending, Resolution, Resolved, Step};
use crate::term::backend::Backend;
use crate::ui::render::render;
use crate::ui::surface::Surface;

/// The editor, a backend and the state between keys.
#[derive(Debug)]
pub struct App<B: Backend> {
    /// The editor state.
    pub editor: Editor,
    backend: B,
    pending: Pending,
    prev: Surface,
    /// The operator and count that wait for a search typed in the command
    /// line (`d/foo<CR>`, `3/foo<CR>`).
    search_wait: (Option<Operator>, Option<usize>),
}

impl<B: Backend> App<B> {
    /// An app that draws `editor` on `backend`.
    pub fn new(editor: Editor, backend: B) -> Self {
        Self {
            editor,
            backend,
            pending: Pending::default(),
            prev: Surface::new(Rect::default()),
            search_wait: (None, None),
        }
    }

    /// The backend. Tests read the screen from it.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// The backend, mutable. The terminal backend refreshes its size.
    pub fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    /// Handle one event.
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Paste(text) if self.editor.mode != Mode::Command => {
                insert::paste_text(&mut self.editor, &text);
            }
            Event::Paste(_) | Event::Resize | Event::Focus(_) => {}
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.editor.mode {
            Mode::Normal => self.normal_key(key),
            Mode::Insert => self.insert_key(key),
            Mode::Command => self.command_key(key),
        }
    }

    /// A key in normal mode goes through the pending-key machine.
    fn normal_key(&mut self, key: KeyEvent) {
        let Step::Run(resolved) = self.pending.push(key, &self.editor.config.keys) else {
            return;
        };
        if let Resolution::Search { forward, operator } = resolved.what {
            self.search_wait = (operator, resolved.count);
            cmdline::open(&mut self.editor, if forward { '/' } else { '?' });
        } else {
            commands::execute(&mut self.editor, resolved);
        }
    }

    /// A key in insert mode: a bound command, `<Esc>`, or a char to type.
    fn insert_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Esc {
            insert::finish_insert(&mut self.editor);
            self.editor.exit_insert();
            return;
        }
        if let Lookup::Found(Action::Command(command)) =
            self.editor.config.keys.insert.lookup(&[key])
        {
            let what = Resolution::Command(command);
            commands::execute(
                &mut self.editor,
                Resolved {
                    count: None,
                    register: None,
                    char_arg: None,
                    what,
                },
            );
        } else if let Some(c) = key.plain_char() {
            insert::insert_text(&mut self.editor, &c.to_string());
        }
    }

    /// A key in command-line mode edits the line, or runs it on `<CR>`.
    fn command_key(&mut self, key: KeyEvent) {
        match cmdline::handle_key(&mut self.editor, key) {
            cmdline::Outcome::Continue => {}
            cmdline::Outcome::Cancel => {
                self.editor.mode = Mode::Normal;
                self.search_wait = (None, None);
            }
            cmdline::Outcome::Submit(prefix, text) => {
                self.editor.mode = Mode::Normal;
                let (operator, count) = std::mem::take(&mut self.search_wait);
                match prefix {
                    '/' | '?' => {
                        search::submit(&mut self.editor, &text, prefix == '/', operator, count);
                    }
                    _ => self
                        .editor
                        .set_error(format!("E492: Not an editor command: {text}")),
                }
            }
        }
    }

    /// Draw one frame: lay out, render, and send the diff to the backend.
    ///
    /// # Errors
    ///
    /// Returns the error of the backend write.
    pub fn render(&mut self) -> io::Result<()> {
        let (w, h) = self.backend.size();
        self.editor.prepare_frame(w, h);
        let mut frame = Surface::new(Rect::new(0, 0, w, h));
        let cursor = render(&self.editor, &mut frame);
        self.backend.draw(&frame, &self.prev, cursor)?;
        self.prev = frame;
        Ok(())
    }

    /// Run until `should_quit`: receive events, handle each one, draw one
    /// frame for each batch of queued events.
    ///
    /// # Errors
    ///
    /// Returns a backend write error.
    pub fn run(
        &mut self,
        events: &Receiver<Event>,
        mut on_resize: impl FnMut(&mut B),
    ) -> io::Result<()> {
        self.render()?;
        while let Ok(first) = events.recv() {
            for event in std::iter::once(first).chain(events.try_iter()) {
                if event == Event::Resize {
                    on_resize(&mut self.backend);
                }
                self.handle_event(event);
            }
            if self.editor.should_quit {
                break;
            }
            self.render()?;
        }
        Ok(())
    }
}
