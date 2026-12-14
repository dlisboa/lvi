//! Literal search with `/`, `?`, `n` and `N`, and the command line.

use vibi::editor::mode::Mode;
use vibi::testing::harness::Harness;

#[track_caller]
fn case(before: &str, keys: &str, after: &str) {
    let mut h = Harness::new(before);
    h.keys(keys);
    assert_eq!(h.markup(), after, "{keys:?} on {before:?}");
}

#[test]
fn search_forward_and_backward() {
    case("|foo bar foo", "/foo<CR>", "foo bar |foo");
    case("foo bar |foo", "?bar<CR>", "foo |bar foo");
    case("|a\nb foo\nc", "/foo<CR>", "a\nb |foo\nc");
}

#[test]
fn n_and_capital_n() {
    case("|x a x b x", "/x<CR>n", "x a x b |x");
    case("|x a x b x", "/x<CR>nN", "x a |x b x");
    case("|x a x b x", "?x<CR>n", "x a |x b x");
    case("|x a x b x", "/x<CR>2n", "|x a x b x");
}

#[test]
fn search_forward_wraps_with_message() {
    let mut h = Harness::new("foo\nbar |foo");
    h.keys("/foo<CR>");
    assert_eq!(h.markup(), "|foo\nbar foo");
    assert_eq!(
        h.message().as_deref(),
        Some("search hit BOTTOM, continuing at TOP")
    );
}

#[test]
fn search_backward_wraps_with_message() {
    let mut h = Harness::new("|foo bar foo");
    h.keys("?foo<CR>");
    assert_eq!(h.markup(), "foo bar |foo");
    assert_eq!(
        h.message().as_deref(),
        Some("search hit TOP, continuing at BOTTOM")
    );
}

#[test]
fn search_not_found_message() {
    let mut h = Harness::new("|abc");
    h.keys("/zz<CR>");
    assert_eq!(h.markup(), "|abc");
    assert_eq!(h.message().as_deref(), Some("E486: Pattern not found: zz"));
    h.keys("n");
    assert_eq!(h.message().as_deref(), Some("E486: Pattern not found: zz"));
}

#[test]
fn n_without_search_is_an_error() {
    let mut h = Harness::new("|abc");
    h.keys("n");
    assert_eq!(
        h.message().as_deref(),
        Some("E35: No previous regular expression")
    );
}

#[test]
fn d_slash_deletes_up_to_match() {
    case("|one two three", "d/thr<CR>", "|three");
    case("one |two three", "d?one<CR>", "|two three");
}

#[test]
fn cmdline_editing() {
    let mut h = Harness::new("|abc abd");
    h.keys("/abx<BS>d");
    assert_eq!(h.mode(), Mode::Command);
    assert!(h.screen().ends_with("/abd"));
    h.keys("<CR>");
    assert_eq!(h.markup(), "abc |abd");
    assert_eq!(h.mode(), Mode::Normal);
}

#[test]
fn cmdline_backspace_on_empty_line_cancels() {
    let mut h = Harness::new("|abc");
    h.keys("/<BS>");
    assert_eq!(h.mode(), Mode::Normal);
    h.keys("/x<Esc>");
    assert_eq!((h.mode(), h.markup()), (Mode::Normal, "|abc".to_string()));
}

#[test]
fn cmdline_ctrl_u_and_arrows() {
    let mut h = Harness::new("|xb ab");
    h.keys("/zzz<C-u>b<Left>a<CR>");
    assert_eq!(h.markup(), "xb |ab");
}

#[test]
fn search_highlight_screen() {
    let mut h = Harness::with_size("|one foo\ntwo foo foo\n", 30, 5);
    h.keys("/foo<CR>");
    h.assert_screen("p1_search");
    let backend = h.app.backend();
    let style = backend.screen.get(4 + 4, 0).map(|c| c.style.bg);
    assert_eq!(
        style,
        Some(h.app.editor.config.theme.search_match.bg),
        "match cells use the search style"
    );
}

#[test]
fn regex_search() {
    case("|a1 b22 c333", "/[0-9]{3}<CR>", "a1 b22 c|333");
    case("|foobar foo", "/\\<lt>foo\\><CR>", "foobar |foo");
}

#[test]
fn smartcase() {
    case("|x Foo foo", "/foo<CR>", "x |Foo foo");
    case("|x foo Foo", "/Foo<CR>", "x foo |Foo");
    case("|x Foo foo", "/foo\\C<CR>", "x Foo |foo");
    case("|x foo Foo", "/\\cFOO<CR>", "x |foo Foo");
}

#[test]
fn invalid_regex_is_an_error() {
    let mut h = Harness::new("|abc");
    h.keys("/a(<CR>");
    assert!(
        h.message().is_some_and(|m| m.starts_with("E383")),
        "{:?}",
        h.message()
    );
}

#[test]
fn star_and_hash_whole_word() {
    case("|foo foobar foo", "*", "foo foobar |foo");
    case("foo foobar |foo", "#", "|foo foobar foo");
}

#[test]
fn incsearch_moves_and_esc_restores_view() {
    let text: String = (1..=60)
        .map(|i| format!("line {i}\n"))
        .collect::<Vec<_>>()
        .concat();
    let mut h = Harness::with_size(&format!("|{text}"), 30, 10);
    h.keys("/line 50");
    assert!(
        h.screen().contains("line 50"),
        "the view shows the first match while typing"
    );
    h.keys("<Esc>");
    assert_eq!(h.app.editor.current().0.top_line, 0);
    assert_eq!(h.app.editor.current().0.cursors.primary().pos, 0);
}

#[test]
fn nohlsearch_hides_highlight() {
    let mut h = Harness::with_size("|foo bar foo", 30, 4);
    h.keys("/foo<CR>:noh<CR>");
    let bg = h.app.backend().screen.get(4, 0).and_then(|c| c.style.bg);
    assert_ne!(bg, h.app.editor.config.theme.search_match.bg);
    h.keys("n");
    let bg = h.app.backend().screen.get(4, 0).and_then(|c| c.style.bg);
    assert_eq!(bg, h.app.editor.config.theme.search_match.bg);
}
