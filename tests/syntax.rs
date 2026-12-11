//! Tree-sitter highlighting: scopes at positions, incremental updates and
//! the limits.

use lvi::core::changeset::{ChangeSet, Edit};
use lvi::syntax::{MAX_BYTES, Syntax};
use lvi::testing::harness::Harness;
use ropey::Rope;

/// The scope of the highlight that covers char `pos` (the innermost one).
fn scope_at(syntax: &Syntax, text: &Rope, pos: usize) -> Option<String> {
    let line = text.char_to_line(pos);
    syntax
        .highlights(text, line..line + 1)
        .iter()
        .rev()
        .find(|h| h.start <= pos && pos < h.end)
        .map(|h| syntax.scope(h.capture).to_string())
}

#[test]
fn rust_keywords_highlighted() {
    let text = Rope::from_str("fn main() {\n    let x = \"hi\"; // note\n}\n");
    let syntax = Syntax::parse(&text, "rust").expect("rust has a grammar");
    assert!(scope_at(&syntax, &text, 0).is_some_and(|s| s.starts_with("keyword")));
    assert!(scope_at(&syntax, &text, 3).is_some_and(|s| s.starts_with("function")));
    assert!(scope_at(&syntax, &text, 25).is_some_and(|s| s.starts_with("string")));
    assert!(scope_at(&syntax, &text, 32).is_some_and(|s| s.starts_with("comment")));
}

#[test]
fn other_languages_parse() {
    for (lang, src) in [
        ("toml", "[a]\nb = 1\n"),
        ("markdown", "# Title\n\ntext\n"),
        ("json", "{\"a\": 1}\n"),
        ("python", "def f():\n    return 1\n"),
        ("javascript", "const a = 1;\n"),
        ("typescript", "let a: number = 1;\n"),
        ("typescriptreact", "const a = <div />;\n"),
        ("go", "package main\n"),
        ("shellscript", "echo hi\n"),
        ("c", "int main(void) { return 0; }\n"),
        ("lua", "local a = 1\n"),
        ("html", "<p>hi</p>\n"),
        ("css", "a { color: red; }\n"),
        ("yaml", "a: 1\n"),
    ] {
        let text = Rope::from_str(src);
        let syntax = Syntax::parse(&text, lang).unwrap_or_else(|| panic!("{lang} has a grammar"));
        assert!(
            !syntax.highlights(&text, 0..1).is_empty(),
            "{lang} has highlights"
        );
    }
}

#[test]
fn unknown_language_no_syntax() {
    assert!(Syntax::parse(&Rope::from_str("hello"), "plaintext").is_none());
}

#[test]
fn huge_file_disables_syntax() {
    let text = Rope::from_str(&"let a = 1;\n".repeat(MAX_BYTES / 10));
    assert!(Syntax::parse(&text, "rust").is_none());
}

/// A tiny xorshift generator, for repeatable random edits.
struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).expect("fits")).expect("fits")
    }
}

#[test]
fn incremental_update_matches_full_parse() {
    let pieces = [
        "fn ",
        "let x = 1;",
        "\n",
        "{",
        "}",
        "\"s\"",
        "// c\n",
        "é",
        "日本",
        "x",
        "",
    ];
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut text = Rope::from_str("fn main() {\n    let a = \"b\";\n}\n");
    let mut syntax = Syntax::parse(&text, "rust").expect("rust");
    for _ in 0..300 {
        let len = text.len_chars();
        let start = rng.next(len + 1);
        let end = (start + rng.next(4)).min(len);
        let insert = pieces[rng.next(pieces.len())];
        let cs = ChangeSet::from_edits(
            len,
            [Edit {
                start,
                end,
                text: Some(insert.to_string()),
            }],
        );
        let old = text.clone();
        cs.apply(&mut text);
        syntax.update(&cs, &old, &text);
        let fresh = Syntax::parse(&text, "rust").expect("rust");
        assert_eq!(
            syntax.sexp(),
            fresh.sexp(),
            "after editing {:?}",
            text.to_string()
        );
    }
}

#[test]
fn rust_highlight_screen() {
    let mut h = Harness::with_size("", 50, 8);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.rs");
    h.keys(&format!(":e {}<CR>", path.display()));
    assert!(h.app.editor.current().1.syntax.is_some());
    let theme = h.app.editor.config.theme.clone();
    let keyword = theme.get("keyword").fg;
    let surface = &h.app.backend().screen;
    let cells = (0..surface.area.h).flat_map(|y| (0..surface.area.w).map(move |x| (x, y)));
    let styled = cells
        .filter_map(|(x, y)| surface.get(x, y))
        .any(|c| c.style.fg == keyword);
    assert!(styled, "a keyword is drawn in the keyword color");
}
