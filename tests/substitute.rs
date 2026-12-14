//! :s with ranges, flags, special replacements, confirm, and repeat.

use vibi::testing::harness::Harness;

fn text_after(before: &str, keys: &str) -> String {
    let mut h = Harness::new(before);
    h.keys(keys);
    h.text()
}

#[test]
fn first_only_and_global() {
    assert_eq!(text_after("|a a a\na a\n", ":s/a/b/<CR>"), "b a a\na a\n");
    assert_eq!(text_after("|a a a\na a\n", ":s/a/b/g<CR>"), "b b b\na a\n");
    assert_eq!(text_after("|a a a\na a\n", ":%s/a/b/g<CR>"), "b b b\nb b\n");
    assert_eq!(text_after("|a a\n", ":s#a#/#g<CR>"), "/ /\n");
}

#[test]
fn case_flags() {
    assert_eq!(
        text_after("|Aa\n", ":s/a/x/g<CR>"),
        "xx\n",
        "smartcase: lower-case pattern ignores case"
    );
    assert_eq!(text_after("|Aa\n", ":s/a/x/gI<CR>"), "Ax\n");
    assert_eq!(text_after("|Aa\n", ":s/A/x/gi<CR>"), "xx\n");
}

#[test]
fn backrefs_and_ampersand() {
    assert_eq!(
        text_after("|john smith\n", ":s/(\\w+) (\\w+)/\\2, \\1/<CR>"),
        "smith, john\n"
    );
    assert_eq!(text_after("|cat\n", ":s/cat/[&]/<CR>"), "[cat]\n");
    assert_eq!(text_after("|cat\n", ":s/cat/\\&/<CR>"), "&\n");
}

#[test]
fn case_transforms() {
    assert_eq!(
        text_after("|hello world\n", ":s/\\w+/\\u&/g<CR>"),
        "Hello World\n"
    );
    assert_eq!(
        text_after("|hello world\n", ":s/hello/\\U&\\E!/<CR>"),
        "HELLO! world\n"
    );
    assert_eq!(text_after("|ABC\n", ":s/ABC/\\L&/<CR>"), "abc\n");
}

#[test]
fn newline_in_replacement() {
    assert_eq!(text_after("|a,b\n", ":s/,/\\r/<CR>"), "a\nb\n");
}

#[test]
fn visual_range_and_count_message() {
    let mut h = Harness::new("|x\nx\nx\n");
    h.keys("Vj:s/x/y/<CR>");
    assert_eq!(h.text(), "y\ny\nx\n");
    assert_eq!(h.message().as_deref(), Some("2 substitutions on 2 lines"));
}

#[test]
fn one_undo_step() {
    let mut h = Harness::new("|a\na\na\n");
    h.keys(":%s/a/b/<CR>u");
    assert_eq!(h.text(), "a\na\na\n");
}

#[test]
fn no_match_message() {
    let mut h = Harness::new("|abc\n");
    h.keys(":s/z/y/<CR>");
    assert_eq!(h.message().as_deref(), Some("E486: Pattern not found: z"));
}

#[test]
fn repeat_substitute() {
    assert_eq!(
        text_after("|a a\na a\n", ":s/a/b/<CR>j:s<CR>"),
        "b a\nb a\n"
    );
    assert_eq!(
        text_after("|a a\na a\n", ":s/a/b/g<CR>j:&&<CR>"),
        "b b\nb b\n"
    );
    assert_eq!(text_after("|a a\na a\n", ":s/a/b/<CR>j&"), "b a\nb a\n");
    assert_eq!(
        text_after("|a\nb a\n", ":s/a/x/<CR>j:s//y/<CR>"),
        "x\nb y\n"
    );
}

#[test]
fn confirm_flag() {
    assert_eq!(text_after("|a a a a\n", ":s/a/b/gc<CR>ynyq"), "b a b a\n");
    assert_eq!(text_after("|a a a\n", ":s/a/b/gc<CR>na"), "a b b\n");
    assert_eq!(text_after("|a a a\n", ":s/a/b/gc<CR>l"), "b a a\n");
    assert_eq!(text_after("|a a\n", ":s/a/b/gc<CR><Esc>"), "a a\n");
}

#[test]
fn count_only_flag() {
    let mut h = Harness::new("|a a\na\n");
    h.keys(":%s/a//gn<CR>");
    assert_eq!(h.text(), "a a\na\n");
    assert_eq!(h.message().as_deref(), Some("3 matches on 2 lines"));
}
