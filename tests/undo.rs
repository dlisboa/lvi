//! Undo and redo through the harness: undo steps, the undo tree, `g-`
//! and `g+`, and the `:undo` picker.

use vibi::editor::mode::Mode;
use vibi::testing::harness::Harness;

/// The text without its final line breaks: `o` on the last line adds
/// one (`keep_cursor_line_real`), and the tests do not check it.
fn text(h: &Harness) -> String {
    h.text().trim_end_matches('\n').to_string()
}

/// True if the focused document has an open history step.
fn step_open(h: &Harness) -> bool {
    h.app.editor.current().1.history.is_open()
}

#[test]
fn undo_after_open_line_undoes_only_the_last_change() {
    let mut h = Harness::new("|");
    h.keys("ifoo<Esc>obar<Esc>obaz<Esc>");
    assert_eq!(text(&h), "foo\nbar\nbaz");
    h.keys("ciwlol<Esc>");
    assert_eq!(text(&h), "foo\nbar\nlol");
    h.keys("u");
    assert_eq!(text(&h), "foo\nbar\nbaz", "u undoes only the change");
    h.keys("u");
    assert_eq!(text(&h), "foo\nbar");
    h.keys("u");
    assert_eq!(text(&h), "foo");
    h.keys("u");
    assert_eq!(text(&h), "");
}

#[test]
fn each_change_closes_its_step_in_normal_mode() {
    let cases = [
        "ihi<Esc>",
        "ahi<Esc>",
        "Ahi<Esc>",
        "Ihi<Esc>",
        "ohi<Esc>",
        "Ohi<Esc>",
        "3ohi<Esc>",
        "cwhi<Esc>",
        "ccx<Esc>",
        "Cx<Esc>",
        "shi<Esc>",
        "Shi<Esc>",
        "Rxy<Esc>",
        "vcx<Esc>",
        "Vcx<Esc>",
        "<C-v>jIx<Esc>",
        "<C-v>jAx<Esc>",
        "<C-v>jcx<Esc>",
        "J",
        "xp",
        "ihi<Esc>gix<Esc>",
        "i<C-o>ohi<Esc>",
        "i<C-o>cwx<Esc>",
        "ohi<Esc>.",
        ":g/a/normal Ax<CR>",
        ":g/a/normal ox<CR>",
    ];
    for keys in cases {
        let mut h = Harness::new("|abc def\nabc def\n");
        h.keys(keys);
        assert_eq!(h.mode(), Mode::Normal, "{keys:?}");
        assert!(!step_open(&h), "{keys:?} leaves a history step open");
    }
}

#[test]
fn open_line_then_change_are_separate_steps() {
    let mut h = Harness::new("|a");
    h.keys("ob<Esc>xu");
    assert_eq!(text(&h), "a\nb");
}

#[test]
fn insert_with_ctrl_o_open_line_is_one_step() {
    let mut h = Harness::new("|a");
    h.keys("ix<C-o>oy<Esc>");
    assert_eq!(text(&h), "xa\ny");
    h.keys("u");
    assert_eq!(text(&h), "a");
    h.keys("ob<Esc>u");
    assert_eq!(text(&h), "a");
}

#[test]
fn a_buffer_switch_in_insert_mode_ends_the_first_step() {
    let mut h = Harness::new("|a");
    h.keys(":enew<CR><C-^>");
    assert_eq!(text(&h), "a");
    h.keys("ix<C-o><C-^>");
    assert_eq!(h.mode(), Mode::Insert);
    h.keys("y<Esc><C-^>");
    assert_eq!(text(&h), "xa");
    assert!(!step_open(&h), "the step of the first buffer ends");
    h.keys("xu");
    assert_eq!(text(&h), "xa", "u undoes only the x");
}
