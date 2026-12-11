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
    /// While browsing the history: the entry shown now.
    pub history_index: Option<usize>,
    /// While browsing the history: the text typed before, which filters
    /// the entries.
    pub typed: String,
    /// While completing with `<Tab>`: the matches and the one shown.
    pub completion: Option<Completion>,
    /// Text shown instead of the prefix, for a prompt such as
    /// `rename: `. Empty for `:`, `/` and `?`.
    pub label: String,
}

/// One completion match in the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    /// The text inserted into the command line.
    pub text: String,
    /// Optional documentation for the completion side panel.
    pub doc: Option<String>,
}

/// The state of `<Tab>` completion in the command line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Completion {
    /// The matches.
    pub items: Vec<CompletionItem>,
    /// The match shown now.
    pub index: usize,
    /// Where the completed word starts in the text, in bytes.
    pub start: usize,
}
