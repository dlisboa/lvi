//! The filetype of a buffer: `:filetype`, `:set ft` (ADR 0014).
//!
//! `Document::open` detects the language. `set_filetype` overrides it
//! until the buffer is loaded again (`:e`) or `detect_filetype` runs. The
//! override is not saved.
//!
//! A change of language has two more effects:
//!
//! - The widen stacks of each view of the document are cleared. Their
//!   ranges came from the ladder of the old language.
//! - A buffer with a path pushes `ExRequest::Lsp(LspAction::Reattach)`, so
//!   the app moves the buffer to the server of the new language. A buffer
//!   with no path has no server.

use super::language::{detect, known_id, known_ids};
use super::view::WidenStacks;
use super::{Editor, ExRequest, LspAction};

impl Editor {
    /// Set the language of the current buffer to `id`. Return the message
    /// for the user: `filetype=yaml`, with a note if the text is too large
    /// for syntax colors.
    ///
    /// # Errors
    ///
    /// Returns `E474` with the list of known ids if `id` is not known.
    pub fn set_filetype(&mut self, id: &str) -> Result<String, String> {
        let language = known_id(id).ok_or_else(|| {
            format!(
                "E474: Unknown filetype: {id} (known: {})",
                known_ids().join(", ")
            )
        })?;
        Ok(self.change_language(Some(language)))
    }

    /// Remove the override: detect the language of the current buffer
    /// again, with the rules of `Config::filetypes`. A buffer with no path
    /// gets no language. Return the message for the user.
    pub fn detect_filetype(&mut self) -> String {
        let doc = self.current().1;
        let language = doc.path.as_deref().and_then(|path| {
            let first = doc.text.line(0).to_string();
            detect(&self.config.filetypes, path, &first)
        });
        self.change_language(language)
    }

    /// The filetype of the current buffer as `:set ft?` shows it:
    /// `filetype=yaml`, or `filetype=` for none.
    pub fn filetype_text(&self) -> String {
        format!("filetype={}", self.current().1.language().unwrap_or(""))
    }

    /// Give the current buffer `language` and parse it again. Clear the
    /// widen stacks of its views. Ask for an LSP reattach if the language
    /// changed and the buffer has a path.
    fn change_language(&mut self, language: Option<&'static str>) -> String {
        let (view, doc) = self.current_mut();
        let id = view.doc;
        let changed = doc.language() != language;
        let has_path = doc.path.is_some();
        let colored = doc.set_language(language);
        for view in self.views.values_mut().filter(|v| v.doc == id) {
            view.widen = WidenStacks::default();
        }
        if changed && has_path {
            self.ex_requests.push(ExRequest::Lsp(LspAction::Reattach));
        }
        let note = if colored {
            ""
        } else {
            " (too large for syntax colors)"
        };
        format!("{}{note}", self.filetype_text())
    }
}
