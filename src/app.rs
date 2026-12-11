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

use crate::commands;
use crate::core::rect::Rect;
use crate::editor::Editor;
use crate::editor::mode::Mode;
use crate::event::Event;
use crate::input::key::{KeyCode, KeyEvent};
use crate::input::pending::{Pending, Step};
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
}

impl<B: Backend> App<B> {
    /// An app that draws `editor` on `backend`.
    pub fn new(editor: Editor, backend: B) -> Self {
        Self {
            editor,
            backend,
            pending: Pending::default(),
            prev: Surface::new(Rect::default()),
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
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Task 1.10 takes the text of Event::Paste"
    )]
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Paste(_) | Event::Resize | Event::Focus(_) => {}
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.editor.mode {
            Mode::Normal => self.normal_key(key),
            Mode::Insert if key.code == KeyCode::Esc => self.editor.exit_insert(),
            Mode::Command if key.code == KeyCode::Esc => self.editor.mode = Mode::Normal,
            Mode::Insert | Mode::Command => {}
        }
    }

    /// A key in normal mode goes through the pending-key machine.
    fn normal_key(&mut self, key: KeyEvent) {
        if let Step::Run(resolved) = self.pending.push(key, &self.editor.config.keys) {
            commands::execute(&mut self.editor, resolved);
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
