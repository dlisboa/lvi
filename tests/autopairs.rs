//! Auto pairs in insert mode (`core::autopair`).

use vibi::testing::harness::Harness;

/// Run `keys` on `before`; return the markup, with `|` at the cursor.
fn run(before: &str, keys: &str) -> String {
    let mut h = Harness::new(before);
    h.keys(keys);
    h.markup()
}

#[test]
fn opening_chars_insert_the_pair() {
    assert_eq!(run("foo|\n", "a("), "foo(|)\n");
    assert_eq!(run("foo|\n", "a\""), "foo\"|\"\n");
    assert_eq!(run("foo|\n", "a["), "foo[|]\n");
    assert_eq!(run("foo|\n", "a{"), "foo{|}\n");
}

#[test]
fn closing_char_moves_over_the_partner() {
    assert_eq!(run("foo|\n", "a(a)"), "foo(a)|\n");
    assert_eq!(run("foo|\n", "a(a, b"), "foo(a, b|)\n");
    assert_eq!(run("foo|\n", "a(a b<Left><Left>)"), "foo(a b)|\n");
}

#[test]
fn quote_inside_a_string_moves_to_the_end() {
    assert_eq!(run("foo|\n", "a\"bar test\""), "foo\"bar test\"|\n");
    assert_eq!(
        run("foo|\n", "a\"bar test<Left><Left><Left><Left>\""),
        "foo\"bar test\"|\n"
    );
}

#[test]
fn pairs_nest() {
    assert_eq!(run("|\n", "iif(f(x"), "if(f(x|))\n");
    assert_eq!(run("|\n", "iif(f(x))"), "if(f(x))|\n");
}

#[test]
fn no_pair_before_a_word_or_after_an_apostrophe_word() {
    assert_eq!(run("|foo\n", "i("), "(|foo\n");
    assert_eq!(run("don|\n", "a'"), "don'|\n");
}

#[test]
fn backspace_deletes_an_empty_pair() {
    assert_eq!(run("|\n", "i(<BS>"), "|\n");
    assert_eq!(run("|\n", "i(a<BS>"), "(|)\n");
}

#[test]
fn one_undo_step_and_dot_repeat() {
    assert_eq!(run("|\n", "i(a<Esc>u"), "|\n");
    let mut h = Harness::new("|\n");
    h.keys("o(a<Esc>.");
    assert_eq!(h.text(), "\n(a)\n(a)\n");
}

#[test]
fn the_option_turns_it_off() {
    let mut h = Harness::new("foo|\n");
    h.app.editor.config.options.autopairs = false;
    h.keys("a(");
    assert_eq!(h.markup(), "foo(|\n");
}

#[test]
fn each_cursor_decides() {
    let mut h = Harness::new("|a\n|b\n");
    h.keys("A(");
    assert_eq!(h.text(), "a()\nb()\n");
}

#[test]
fn escaped_chars_stay_in_the_pair() {
    assert_eq!(run("|\n", "i\"foo\\\""), "\"foo\\\"|\"\n");
    assert_eq!(run("|\n", "i'foo\\'"), "'foo\\'|'\n");
    assert_eq!(run("|\n", "i\"foo\\\"bar\""), "\"foo\\\"bar\"|\n");
    assert_eq!(run("|\n", "i(a\\)"), "(a\\)|)\n");
    assert_eq!(run("|\n", "i(a\\) b)"), "(a\\) b)|\n");
    assert_eq!(run("|\n", "i[\\]"), "[\\]|]\n");
    assert_eq!(run("|\n", "i\\("), "\\(|\n");
}
