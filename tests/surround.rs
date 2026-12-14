//! Native surround: `s`, `ss`, `S`, `ys`, `ds`, `cs` and visual `S`.

use vibi::testing::harness::Harness;

#[track_caller]
fn text_after(before: &str, keys: &str) -> String {
    let mut h = Harness::new(before);
    h.keys(keys);
    h.text()
}

#[test]
fn ysiw_paren() {
    let mut h = Harness::new("|foo bar");
    h.keys("ysiw)");
    assert_eq!(h.text(), "(foo) bar");
    assert_eq!(h.markup(), "|(foo) bar");
    assert_eq!(text_after("f|oo bar", "ysiwb"), "(foo) bar");
}

#[test]
fn ysiw_open_paren_adds_spaces() {
    assert_eq!(text_after("|foo bar", "ysiw("), "( foo ) bar");
    assert_eq!(text_after("|foo bar", "ysiw{"), "{ foo } bar");
    assert_eq!(text_after("|foo bar", "ysiw]"), "[foo] bar");
}

#[test]
fn ys_with_motion() {
    assert_eq!(text_after("|foo bar", "ys$'"), "'foo bar'");
    assert_eq!(text_after("|foo bar", "ysw*"), "*foo* bar");
}

#[test]
fn yss_quote() {
    assert_eq!(text_after("  foo |bar\nx", "yss\""), "  \"foo bar\"\nx");
}

#[test]
fn ds_quote() {
    let mut h = Harness::new("say \"h|i\" now");
    h.keys("ds\"");
    assert_eq!(h.markup(), "say |hi now");
}

#[test]
fn ds_paren_variants() {
    assert_eq!(text_after("f(a|b)", "ds)"), "fab");
    assert_eq!(text_after("f( a|b )", "ds("), "fab");
    assert_eq!(text_after("f( a|b )", "ds)"), "f ab ");
}

#[test]
fn ds_nested_innermost() {
    assert_eq!(text_after("((a|))", "ds("), "(a)");
    assert_eq!(text_after("[{a|}]", "dsB"), "[a]");
}

#[test]
fn ds_without_pair_fails() {
    let mut h = Harness::new("a|b");
    h.keys("ds)");
    assert_eq!(h.text(), "ab");
}

#[test]
fn cs_quote_to_paren() {
    assert_eq!(text_after("\"h|i\"", "cs\")"), "(hi)");
    assert_eq!(text_after("\"h|i\"", "cs\"("), "( hi )");
    assert_eq!(text_after("( h|i )", "cs('"), "'hi'");
}

#[test]
fn cs_tag() {
    assert_eq!(text_after("<a>h|i</a>", "cst\""), "\"hi\"");
    assert_eq!(
        text_after("\"h|i\"", "cs\"tdiv class=\"x\"<CR>"),
        "<div class=\"x\">hi</div>"
    );
}

#[test]
fn ys_tag_prompt() {
    let mut h = Harness::new("|foo bar");
    h.keys("ysiwt");
    assert!(h.screen().contains('<'));
    h.keys("b<CR>");
    assert_eq!(h.text(), "<b>foo</b> bar");
}

#[test]
fn visual_s_bracket() {
    assert_eq!(text_after("|foo bar", "veS]"), "[foo] bar");
    assert_eq!(text_after("|foo\nbar", "VS\""), "\"foo\"\nbar");
}

#[test]
fn surround_multicursor() {
    assert_eq!(text_after("|foo\n|bar", "ysiw\""), "\"foo\"\n\"bar\"");
    assert_eq!(text_after("(|a) (|b)", "ds("), "a b");
    assert_eq!(text_after("'|a' '|b'", "cs'\""), "\"a\" \"b\"");
}

#[test]
fn surround_is_one_undo_step() {
    assert_eq!(text_after("|foo\n|bar", "ysiw\"u"), "foo\nbar");
}

#[test]
fn surround_dot_repeat() {
    assert_eq!(text_after("|foo bar", "ysiw\"W."), "\"foo\" \"bar\"");
    assert_eq!(text_after("'|a' 'b'", "ds'W."), "a b");
}

#[test]
fn s_surrounds_a_text_object() {
    assert_eq!(text_after("fo|o bar", "saw)"), "(foo) bar");
    assert_eq!(text_after("fo|o bar", "saw("), "( foo ) bar");
    assert_eq!(text_after("fo|o bar", "siw\""), "\"foo\" bar");
    assert_eq!(text_after("(a |b)", "sib]"), "([a b])");
}

#[test]
fn s_surrounds_a_motion_and_repeats() {
    assert_eq!(text_after("|foo bar", "s$'"), "'foo bar'");
    assert_eq!(text_after("|foo\nbar", "saw)j."), "(foo)\n(bar)");
}

#[test]
fn ss_and_capital_s_surround_the_line() {
    assert_eq!(text_after("  fo|o\nbar", "ss)"), "  (foo)\nbar");
    assert_eq!(text_after("  fo|o\nbar", "S)"), "  (foo)\nbar");
    assert_eq!(text_after("|a\nb\nc", "2S\""), "\"a\nb\"\nc");
}

#[test]
fn s_no_longer_substitutes() {
    assert_eq!(text_after("|foo", "s<Esc>"), "foo");
}
