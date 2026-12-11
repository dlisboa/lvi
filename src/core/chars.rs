//! Character classes for word motions (`w`, `b`, `e` and the `W` forms).
//!
//! Vi splits text into words by class. A small word (`w`) is a run of
//! `Word` chars or a run of `Punct` chars. A big word (`W`) is a run of
//! chars that are not whitespace, so `big_word` puts `Punct` chars in the
//! `Word` class.

/// The class of a char, for word motions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharClass {
    /// A space or a tab.
    Space,
    /// A line ending: `\n` or `\r`.
    Eol,
    /// A letter, a digit or `_`. For big words, also punctuation.
    Word,
    /// Punctuation and symbols, for small words only.
    Punct,
}

/// The class of `c`. If `big_word` is true, punctuation is `Word`.
pub fn char_class(c: char, big_word: bool) -> CharClass {
    match c {
        '\n' | '\r' => CharClass::Eol,
        c if c.is_whitespace() => CharClass::Space,
        c if big_word || c.is_alphanumeric() || c == '_' => CharClass::Word,
        _ => CharClass::Punct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_for_small_word() {
        assert_eq!(char_class('a', false), CharClass::Word);
        assert_eq!(char_class('_', false), CharClass::Word);
        assert_eq!(char_class('9', false), CharClass::Word);
        assert_eq!(char_class('é', false), CharClass::Word);
        assert_eq!(char_class('.', false), CharClass::Punct);
        assert_eq!(char_class(' ', false), CharClass::Space);
        assert_eq!(char_class('\t', false), CharClass::Space);
        assert_eq!(char_class('\n', false), CharClass::Eol);
    }

    #[test]
    fn big_word_merges_word_and_punct() {
        assert_eq!(char_class('.', true), CharClass::Word);
        assert_eq!(char_class('a', true), CharClass::Word);
        assert_eq!(char_class(' ', true), CharClass::Space);
    }
}
