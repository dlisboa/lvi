//! The message line: the last row of the screen, outside command-line mode.

/// How important a message is. The UI picks the style from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Information, for example "3 lines written".
    Info,
    /// A warning.
    Warn,
    /// An error, for example "E492: Not an editor command".
    Error,
}

/// A message for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The text.
    pub text: String,
    /// The level.
    pub level: Level,
}

/// The `:` or `/` line that the user edits in command-line mode.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CmdLine {
    /// The char that opened the line: `:`, `/` or `?`.
    pub prefix: char,
    /// The text after the prefix.
    pub text: String,
    /// The cursor position in `text`, in chars.
    pub cursor: usize,
}
