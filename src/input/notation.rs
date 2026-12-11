//! Vim key notation: `"ihello<Esc>"`, `"<C-w>v"`, `"<A-o>"`, `"<lt>"`.
//!
//! The notation is used in tests, in `user_config.rs` and in the docs.
//! A plain char is itself. A name in `<…>` is a special key, with optional
//! modifier prefixes `C-` (Ctrl), `A-` or `M-` (Alt) and `S-` (Shift).
//! Names and prefixes are case-insensitive.
//!
//! | Notation | Key |
//! |---|---|
//! | `<Esc>` `<CR>` `<Enter>` `<BS>` `<Tab>` `<S-Tab>` `<Space>` | named keys |
//! | `<Up>` `<Down>` `<Left>` `<Right>` `<Home>` `<End>` `<PageUp>` `<PageDown>` `<Del>` `<Insert>` | named keys |
//! | `<F1>` … `<F12>` | function keys |
//! | `<lt>` `<bar>` `<Bslash>` | the chars `<`, `|`, `\` |
//! | `<C-w>` `<A-o>` `<C-A-x>` | a char with modifiers |
//!
//! An unknown name is an error, so a typo in a key binding fails at
//! start-up. A `<` with no `>` after it is the char `<`.

use super::key::{KeyCode, KeyEvent, Mods};

/// Parse a key notation string into keys.
///
/// # Errors
///
/// Returns an error that names the bad part if a `<…>` name is unknown.
pub fn parse_keys(s: &str) -> Result<Vec<KeyEvent>, String> {
    let mut keys = Vec::new();
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if c == '<'
            && let Some(close) = rest.find('>')
            && close > 1
        {
            keys.push(parse_bracketed(&rest[1..close])?);
            rest = &rest[close + 1..];
        } else {
            keys.push(KeyEvent::char(c));
            rest = &rest[c.len_utf8()..];
        }
    }
    Ok(keys)
}

/// Parse exactly one key. For tests and for code with fixed notation.
///
/// # Panics
///
/// Panics if `s` is not exactly one valid key.
pub fn key(s: &str) -> KeyEvent {
    match parse_keys(s).as_deref() {
        Ok([one]) => *one,
        other => panic!("{s:?} is not one key: {other:?}"),
    }
}

/// Parse the inside of `<…>`: modifier prefixes, then a name or a char.
fn parse_bracketed(inner: &str) -> Result<KeyEvent, String> {
    let mut mods = Mods::NONE;
    let mut name = inner;
    while name.len() > 2 && name.as_bytes()[1] == b'-' {
        mods = mods
            | match name.as_bytes()[0].to_ascii_lowercase() {
                b'c' => Mods::CTRL,
                b'a' | b'm' => Mods::ALT,
                b's' => Mods::SHIFT,
                _ => return Err(format!("unknown modifier in <{inner}>")),
            };
        name = &name[2..];
    }
    let code = named_key(name).ok_or_else(|| format!("unknown key name <{inner}>"))?;
    Ok(KeyEvent::new(code, mods))
}

/// A key name (case-insensitive) or a single char.
fn named_key(name: &str) -> Option<KeyCode> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Some(KeyCode::Char(c));
    }
    let code = match name.to_ascii_lowercase().as_str() {
        "esc" => KeyCode::Esc,
        "cr" | "enter" | "return" => KeyCode::Enter,
        "bs" | "backspace" => KeyCode::Backspace,
        "tab" => KeyCode::Tab,
        "space" => KeyCode::Char(' '),
        "lt" => KeyCode::Char('<'),
        "bar" => KeyCode::Char('|'),
        "bslash" => KeyCode::Char('\\'),
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" => KeyCode::PageUp,
        "pagedown" => KeyCode::PageDown,
        "del" | "delete" => KeyCode::Delete,
        "insert" => KeyCode::Insert,
        f if f.starts_with('f') => return function_key(&f[1..]),
        _ => return None,
    };
    Some(code)
}

/// `F1` to `F12`.
fn function_key(number: &str) -> Option<KeyCode> {
    let n: u8 = number.parse().ok()?;
    (1..=12).contains(&n).then_some(KeyCode::F(n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::key::{KeyCode, KeyEvent, Mods};

    #[test]
    fn notation_roundtrip() {
        for s in [
            "<C-w>v",
            "ihello<Esc>",
            "<A-o>",
            "<lt>",
            "<Space>f",
            "<S-Tab><CR><BS>",
            "<C-A-x>",
            "<F5><Del><Up>",
        ] {
            let keys = parse_keys(s).expect(s);
            let back: String = keys.iter().map(ToString::to_string).collect();
            assert_eq!(back, s, "{s}");
        }
    }

    #[test]
    fn plain_space_and_names_are_case_insensitive() {
        assert_eq!(parse_keys(" ").expect("space"), vec![KeyEvent::char(' ')]);
        assert_eq!(key("<esc>"), KeyEvent::new(KeyCode::Esc, Mods::NONE));
        assert_eq!(key("<c-W>"), KeyEvent::new(KeyCode::Char('w'), Mods::CTRL));
        assert_eq!(key("<S-a>"), KeyEvent::char('A'));
        assert_eq!(key("<Enter>"), key("<CR>"));
    }

    #[test]
    fn unknown_name_is_an_error() {
        assert!(parse_keys("<Foo>").is_err());
        assert!(parse_keys("<C-ww>").is_err());
    }

    #[test]
    fn lone_lt_is_literal() {
        assert_eq!(
            parse_keys("d<").expect("ok"),
            vec![KeyEvent::char('d'), KeyEvent::char('<')]
        );
    }
}
