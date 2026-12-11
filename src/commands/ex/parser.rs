//! Split an ex command line into its parts.
//!
//! ```text
//! :42            range "42"
//! :w! out.txt    name "w", bang, args "out.txt"
//! :write-quit    name "write-quit"
//! ```
//!
//! Phase 1 understands only a line number as a range. Phase 2 adds `%`,
//! `.`, `$`, marks, patterns and offsets (`range.rs`).

/// The parts of one ex command line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedEx {
    /// The range before the name, as typed.
    pub range_text: String,
    /// The command name, as typed: letters and `-`.
    pub name: String,
    /// True if `!` follows the name.
    pub bang: bool,
    /// The rest of the line, without surrounding blanks.
    pub args: String,
}

/// Parse one ex command line. A leading `:` is allowed.
pub fn parse(line: &str) -> ParsedEx {
    let line = line.trim_start().trim_start_matches(':').trim_start();
    let range_len = line.chars().take_while(char::is_ascii_digit).count();
    let (range_text, rest) = line.split_at(range_len);
    let rest = rest.trim_start();
    let name_len = rest
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() || *c == '-')
        .count();
    let (name, rest) = rest.split_at(name_len);
    let (bang, rest) = match rest.strip_prefix('!') {
        Some(after) => (true, after),
        None => (false, rest),
    };
    ParsedEx {
        range_text: range_text.to_string(),
        name: name.to_string(),
        bang,
        args: rest.trim().to_string(),
    }
}
