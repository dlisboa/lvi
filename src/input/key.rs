//! Key events: one key with its modifiers.
//!
//! Normal form, so that equal keys compare equal:
//!
//! - Shift on a char is part of the char: `A` is `Char('A')` without
//!   `SHIFT`. `SHIFT` is kept only for named keys, for example `<S-Tab>`
//!   is `BackTab` and `<S-Up>` is `Up` with `SHIFT`.
//! - Ctrl with an ASCII letter uses the lowercase letter: `<C-w>`.
//!
//! `Display` prints Vim notation, so `key.to_string()` gives `"<C-w>"`.
//! `input::notation` parses it back.

use std::fmt;
use std::ops::BitOr;

/// A key without its modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyCode {
    /// A printable char, or a letter with `CTRL` or `ALT`.
    Char(char),
    /// Escape.
    Esc,
    /// Enter (Return).
    Enter,
    /// Backspace.
    Backspace,
    /// Tab.
    Tab,
    /// Shift-Tab.
    BackTab,
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Forward delete.
    Delete,
    /// Insert.
    Insert,
    /// A function key, F1 to F12.
    F(u8),
}

/// A set of modifier keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Mods(u8);

impl Mods {
    /// No modifier.
    pub const NONE: Mods = Mods(0);
    /// Control.
    pub const CTRL: Mods = Mods(1);
    /// Alt (Option on macOS, with "Use Option as Meta key").
    pub const ALT: Mods = Mods(2);
    /// Shift, for named keys only. See the module doc.
    pub const SHIFT: Mods = Mods(4);

    /// True if all modifiers in `other` are in `self`.
    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }

    /// `self` without the modifiers in `other`.
    #[must_use]
    pub fn without(self, other: Mods) -> Mods {
        Mods(self.0 & !other.0)
    }

    /// Build from the xterm modifier parameter: `1 + bits`, where the bits
    /// are 1 = shift, 2 = alt, 4 = ctrl.
    pub fn from_xterm_param(param: u16) -> Mods {
        let bits = param.saturating_sub(1);
        let mut mods = Mods::NONE;
        if bits & 1 != 0 {
            mods = mods | Mods::SHIFT;
        }
        if bits & 2 != 0 {
            mods = mods | Mods::ALT;
        }
        if bits & 4 != 0 {
            mods = mods | Mods::CTRL;
        }
        mods
    }
}

impl BitOr for Mods {
    type Output = Mods;
    fn bitor(self, rhs: Mods) -> Mods {
        Mods(self.0 | rhs.0)
    }
}

/// One key press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyEvent {
    /// The key.
    pub code: KeyCode,
    /// The modifiers.
    pub mods: Mods,
}

impl KeyEvent {
    /// A key in normal form (see the module doc).
    pub fn new(code: KeyCode, mods: Mods) -> Self {
        let (code, mods) = match code {
            KeyCode::Char(c) if mods.contains(Mods::SHIFT) => {
                (KeyCode::Char(upper(c)), mods.without(Mods::SHIFT))
            }
            KeyCode::Char(c) if mods.contains(Mods::CTRL) => {
                (KeyCode::Char(c.to_ascii_lowercase()), mods)
            }
            KeyCode::Tab if mods.contains(Mods::SHIFT) => {
                (KeyCode::BackTab, mods.without(Mods::SHIFT))
            }
            other => (other, mods),
        };
        Self { code, mods }
    }

    /// A char without modifiers.
    pub fn char(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            mods: Mods::NONE,
        }
    }

    /// The char of a plain key (no Ctrl, no Alt), for typing in insert mode.
    pub fn plain_char(&self) -> Option<char> {
        match self.code {
            KeyCode::Char(c) if self.mods == Mods::NONE => Some(c),
            _ => None,
        }
    }
}

/// Uppercase one char. A char with a multi-char uppercase stays the same.
fn upper(c: char) -> char {
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

impl fmt::Display for KeyEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = code_name(self.code);
        if self.mods == Mods::NONE && name.chars().count() == 1 {
            return f.write_str(&name);
        }
        f.write_str("<")?;
        for (m, prefix) in [(Mods::CTRL, "C-"), (Mods::ALT, "A-"), (Mods::SHIFT, "S-")] {
            if self.mods.contains(m) {
                f.write_str(prefix)?;
            }
        }
        write!(f, "{name}>")
    }
}

/// The notation name of a key, without `<` and `>`. A plain char is
/// itself, except for space and `<`.
fn code_name(code: KeyCode) -> String {
    let name = match code {
        KeyCode::Char(' ') => "Space",
        KeyCode::Char('<') => "lt",
        KeyCode::Char(c) => return c.to_string(),
        KeyCode::Esc => "Esc",
        KeyCode::Enter => "CR",
        KeyCode::Backspace => "BS",
        KeyCode::Tab => "Tab",
        KeyCode::BackTab => "S-Tab",
        KeyCode::Up => "Up",
        KeyCode::Down => "Down",
        KeyCode::Left => "Left",
        KeyCode::Right => "Right",
        KeyCode::Home => "Home",
        KeyCode::End => "End",
        KeyCode::PageUp => "PageUp",
        KeyCode::PageDown => "PageDown",
        KeyCode::Delete => "Del",
        KeyCode::Insert => "Insert",
        KeyCode::F(n) => return format!("F{n}"),
    };
    name.to_string()
}
