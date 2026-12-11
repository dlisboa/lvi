//! Split an ex command line into its parts.
//!
//! `parse` returns the range text, the name, the `!` and the arguments.
//! `range::split` finds where the range ends. A name is a run of letters
//! and `-`, or one of the special names `&`, `>`, `<` and `!`. In `:>>`, the
//! second `>` is an argument: each one adds a level.

/// The parts of one ex command line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedEx {
    /// The range before the name, as typed.
    pub range_text: String,
    /// The command name, as typed.
    pub name: String,
    /// True if `!` follows the name.
    pub bang: bool,
    /// The rest of the line, without surrounding blanks.
    pub args: String,
}

/// Parse one ex command line. A leading `:` is allowed.
pub fn parse(line: &str) -> ParsedEx {
    let line = line.trim_start().trim_start_matches(':');
    let (range_text, rest) = super::range::split(line);
    ParsedEx {
        range_text: range_text.to_string(),
        ..parse_command(rest)
    }
}

/// Parse the part after the range: name, `!`, arguments.
pub fn parse_command(rest: &str) -> ParsedEx {
    let rest = rest.trim_start();
    let name_len = match rest.chars().next() {
        Some('&' | '>' | '<' | '!') => 1,
        _ => rest
            .chars()
            .take_while(|c| c.is_ascii_alphabetic() || *c == '-')
            .count(),
    };
    let (name, rest) = rest.split_at(name_len);
    let (bang, rest) = match rest.strip_prefix('!') {
        Some(after) if name != "!" => (true, after),
        _ => (false, rest),
    };
    ParsedEx {
        range_text: String::new(),
        name: name.to_string(),
        bang,
        args: rest.trim().to_string(),
    }
}
