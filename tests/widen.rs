//! Widen and narrow the selection (`<A-o>`, `<A-i>`), and the `<Space>`
//! leader.

use lvi::editor::mode::{Mode, VisualKind};
use lvi::testing::harness::Harness;

#[track_caller]
fn text_after(before: &str, keys: &str) -> String {
    let mut h = Harness::new(before);
    h.keys(keys);
    h.text()
}

#[test]
fn alt_o_word_then_quotes_then_parens() {
    let mut h = Harness::new("f(\"a|bc d\")");
    h.keys("<A-o>");
    assert_eq!(h.app.editor.mode, Mode::Visual(VisualKind::Char));
    assert_eq!(text_after("f(\"a|bc d\")", "<A-o>d"), "f(\" d\")");
    assert_eq!(text_after("f(\"a|bc d\")", "<A-o><A-o>d"), "f(\"d\")");
    assert_eq!(text_after("f(\"a|bc d\")", "<A-o><A-o><A-o>d"), "f(\"\")");
    assert_eq!(text_after("f(\"a|bc d\")", "<A-o><A-o><A-o><A-o>d"), "f()");
    assert_eq!(
        text_after("f(\"a|bc d\")", "<A-o><A-o><A-o><A-o><A-o>d"),
        "f"
    );
}

#[test]
fn alt_o_multiline_block_then_paragraph() {
    let before = "fn x() {\n    a|b\n}\n\nnext\n";
    assert_eq!(
        text_after(before, "<A-o><A-o><A-o>d"),
        "fn x() {\n}\n\nnext\n"
    );
    assert_eq!(
        text_after(before, "<A-o><A-o><A-o><A-o>d"),
        "fn x() \n\nnext\n"
    );
    assert_eq!(text_after(before, "<A-o><A-o><A-o><A-o><A-o>d"), "\nnext\n");
}

#[test]
fn alt_o_ends_at_whole_file() {
    let mut h = Harness::new("a|b\n\ncd\n");
    h.keys("<A-o><A-o><A-o><A-o><A-o><A-o>");
    h.keys("d");
    assert_eq!(h.text(), "");
}

#[test]
fn alt_i_steps_back() {
    assert_eq!(
        text_after("f(\"a|bc d\")", "<A-o><A-o><A-o><A-i><A-i>d"),
        "f(\" d\")"
    );
    let mut h = Harness::new("f(a|b)");
    h.keys("<A-o><A-i>");
    assert_eq!(h.app.editor.mode, Mode::Normal);
    assert_eq!(h.markup(), "f(a|b)");
}

#[test]
fn alt_o_multicursor_each_own_stack() {
    assert_eq!(text_after("(|a) [b|b]", "<A-o><A-o>d"), " ");
    assert_eq!(text_after("(|a) [b|b]", "<A-o><A-o><A-i>d"), "() []");
}

#[test]
fn alt_o_then_d() {
    assert_eq!(text_after("x [o|ne two] y", "<A-o><A-o><A-o>d"), "x [] y");
}

#[test]
fn space_leader() {
    let mut h = Harness::new("|a\nb");
    h.keys("<Space>wv");
    assert_eq!(h.app.editor.views.len(), 2);
    h.keys("<Space>f");
    assert!(h.app.layers.has("picker"));
    h.keys("<Esc>");
    h.keys("/a<CR><C-l>");
    assert!(!h.app.editor.hlsearch);
}

#[test]
fn clear_command_is_nohlsearch() {
    let mut h = Harness::new("|a a\n");
    h.keys("/a<CR>");
    assert!(h.app.editor.hlsearch);
    h.keys(":clear<CR>");
    assert!(!h.app.editor.hlsearch);
}
