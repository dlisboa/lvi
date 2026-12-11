//! The theme: one `Style` for each part of the UI.
//!
//! Phase 1 has a fixed list of fields. Phase 3 replaces them with dotted
//! scope names (`ui.statusline.insert`, `keyword`) for syntax colors.

use super::style::Style;

/// The styles of the UI parts. `config::themes` builds the values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// Text and the editor background.
    pub text: Style,
    /// Line numbers.
    pub gutter: Style,
    /// The line number of the cursor line.
    pub gutter_current: Style,
    /// The background of the cursor line.
    pub cursorline: Style,
    /// The mode label in normal mode.
    pub status_normal: Style,
    /// The mode label in insert mode.
    pub status_insert: Style,
    /// The mode label in command-line mode.
    pub status_command: Style,
    /// The mode label in the visual modes.
    pub status_visual: Style,
    /// The mode label in replace mode.
    pub status_replace: Style,
    /// The status line of the focused view.
    pub status_text: Style,
    /// The status line of other views (Phase 2).
    pub status_inactive: Style,
    /// An information message.
    pub message_info: Style,
    /// An error message.
    pub message_error: Style,
    /// A search match (Task 1.10).
    pub search_match: Style,
    /// A visual selection (Phase 2).
    pub selection: Style,
    /// The `~` on rows after the end of the file.
    pub tilde: Style,
    /// The body of a popup.
    pub popup: Style,
    /// The border and title of a popup.
    pub popup_border: Style,
    /// The selected item of a menu.
    pub popup_selected: Style,
    /// A key in the which-key popup.
    pub which_key_key: Style,
    /// The gutter sign and message of an error diagnostic.
    pub diagnostic_error: Style,
    /// The same, for a warning.
    pub diagnostic_warning: Style,
    /// The same, for an information or a hint.
    pub diagnostic_info: Style,
    /// A cursor other than the primary cursor (the terminal shows only
    /// one cursor, so the others are drawn).
    pub secondary_cursor: Style,
}
