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

#[test]
fn a_change_after_undo_keeps_the_old_branch() {
    let mut h = Harness::new("|");
    h.keys("ione<Esc>otwo<Esc>uothree<Esc>");
    assert_eq!(text(&h), "one\nthree");
    h.keys("u");
    assert_eq!(text(&h), "one");
    h.keys("<C-r>");
    assert_eq!(text(&h), "one\nthree", "redo goes to the newest branch");
    h.keys("g-");
    assert_eq!(
        text(&h),
        "one\ntwo",
        "g- goes back in time, to the old branch"
    );
    h.keys("g-");
    assert_eq!(text(&h), "one");
    h.keys("g+g+");
    assert_eq!(text(&h), "one\nthree");
    h.keys("g+");
    assert_eq!(h.message().as_deref(), Some("Already at newest change"));
    h.keys("3g-");
    assert_eq!(text(&h), "");
    h.keys("g-");
    assert_eq!(h.message().as_deref(), Some("Already at oldest change"));
}

#[test]
fn undo_back_to_the_saved_revision_is_not_modified() {
    let mut h = Harness::new("|a");
    h.keys("xu");
    assert!(!h.app.editor.current().1.is_modified());
    h.keys("x");
    assert!(h.app.editor.current().1.is_modified());
}

#[test]
fn g_minus_is_not_repeated_by_dot() {
    let mut h = Harness::new("|abc");
    h.keys("xg-.");
    assert_eq!(text(&h), "bc", ". repeats x, not g-");
}

/// `ione<Esc>otwo<Esc>uothree<Esc>`, a minute apart: revisions 1 (one),
/// 2 (two) and 3 (three), with 2 and 3 children of 1.
fn branched() -> Harness {
    let mut h = Harness::with_size("|", 80, 16);
    for keys in ["ione<Esc>", "otwo<Esc>", "u", "othree<Esc>"] {
        h.keys(keys);
        h.tick(60_000);
    }
    h
}

#[test]
fn undo_picker_shows_the_tree_and_previews_the_selected_revision() {
    let mut h = branched();
    h.keys(":undo<CR>");
    assert!(h.app.layers.has("undo-tree"), "{}", h.screen());
    let screen = h.screen();
    assert!(screen.contains("@ 3"), "the current revision:\n{screen}");
    assert!(screen.contains("| * 2"), "the old branch:\n{screen}");
    assert!(screen.contains("three"), "preview of 3:\n{screen}");
    h.keys("j");
    let screen = h.screen();
    assert!(
        screen.contains("two") && !screen.contains("three"),
        "{screen}"
    );
    assert_eq!(text(&h), "one\nthree", "moving changes nothing");
}

#[test]
fn undo_picker_enter_jumps_and_esc_cancels() {
    let mut h = branched();
    h.keys(":undo<CR>j<Esc>");
    assert!(!h.app.layers.has("undo-tree"));
    assert_eq!(text(&h), "one\nthree", "Esc changes nothing");
    h.keys(":undotree<CR>j<CR>");
    assert!(!h.app.layers.has("undo-tree"));
    assert_eq!(text(&h), "one\ntwo", "Enter jumps to revision 2");
    assert_eq!(h.app.editor.current().1.history.revision(), 2);
    h.keys("u<C-r>");
    assert_eq!(text(&h), "one\ntwo", "redo follows the branch of the jump");
    h.keys(":undo<CR>G<CR>");
    assert_eq!(text(&h), "", "G selects the root");
}

#[test]
fn undo_picker_without_changes_shows_a_message() {
    let mut h = Harness::new("|a");
    h.keys(":undo<CR>");
    assert!(!h.app.layers.has("undo-tree"));
    assert_eq!(h.message().as_deref(), Some("No changes to show"));
}

#[test]
fn undo_picker_snapshot() {
    let mut h = branched();
    h.keys("g-");
    h.app.editor.current_mut().1.mark_saved();
    h.keys("g+:undo<CR>");
    h.assert_screen("undo_tree");
}

#[test]
fn undo_with_ctrl_o_keeps_the_insert_session_one_step() {
    let mut h = Harness::new("|a");
    h.keys("xib<Esc>");
    assert_eq!(text(&h), "b");
    h.keys("ix<C-o>uyz<Esc>");
    assert_eq!(text(&h), "yzb");
    h.keys("u");
    assert_eq!(text(&h), "b", "the typing after <C-o>u is one step");
}

#[test]
fn undo_picker_from_ctrl_o_jumps() {
    let mut h = Harness::new("|a");
    h.keys("xib<Esc>ix<C-o>:undo<CR>");
    assert!(h.app.layers.has("undo-tree"));
    h.keys("G<CR>");
    assert_eq!(text(&h), "a");
    assert!(!step_open(&h));
}

#[test]
fn space_u_opens_the_undo_picker() {
    let mut h = branched();
    h.keys("<Space>u");
    assert!(h.app.layers.has("undo-tree"), "{}", h.screen());
    h.keys("<Esc>");
    assert!(!h.app.layers.has("undo-tree"));
}
