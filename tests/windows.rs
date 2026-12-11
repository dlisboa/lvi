//! Windows: :sp, :vsp, <C-w> commands, and several views of one document.

use lvi::core::rect::Rect;
use lvi::testing::harness::Harness;

fn areas(h: &Harness) -> Vec<Rect> {
    let editor = &h.app.editor;
    editor
        .layout
        .views()
        .iter()
        .map(|id| editor.views[id].area)
        .collect()
}

fn focus_area(h: &Harness) -> Rect {
    h.app.editor.current().0.area
}

#[test]
fn sp_then_vsp_areas() {
    let mut h = Harness::new("|a\nb\n");
    h.keys(":sp<CR>:vsp<CR>");
    assert_eq!(
        areas(&h),
        vec![
            Rect::new(0, 0, 39, 11),
            Rect::new(40, 0, 40, 11),
            Rect::new(0, 11, 80, 12)
        ]
    );
    assert_eq!(
        focus_area(&h),
        Rect::new(0, 0, 39, 11),
        "the new window has the focus"
    );
    assert!(
        h.screen().lines().next().is_some_and(|l| l.contains('│')),
        "a separator between the side-by-side windows"
    );
}

#[test]
fn close_last_window_quits() {
    let mut h = Harness::new("|a\n");
    h.keys("<C-w>q");
    assert!(h.app.editor.should_quit);
}

#[test]
fn q_in_split_closes_window_only() {
    let mut h = Harness::new("|a\n");
    h.keys("x:sp<CR>:q<CR>");
    assert!(!h.app.editor.should_quit);
    assert_eq!(h.app.editor.views.len(), 1);
    assert_eq!(focus_area(&h), Rect::new(0, 0, 80, 23));
}

#[test]
fn ctrl_w_hjkl_geometric() {
    let mut h = Harness::new("|a\n");
    h.keys(":sp<CR>:vsp<CR>");
    let top_left = h.app.editor.focus;
    h.keys("<C-w>l");
    assert_eq!(focus_area(&h).x, 40);
    h.keys("<C-w>j");
    assert_eq!(focus_area(&h).y, 11);
    h.keys("<C-w>k");
    assert_eq!(
        h.app.editor.focus, top_left,
        "up from the bottom goes to the window over the cursor column"
    );
    h.keys("<C-w><C-l><C-w>h");
    assert_eq!(h.app.editor.focus, top_left);
    h.keys("<C-w>w<C-w>w<C-w>w");
    assert_eq!(h.app.editor.focus, top_left, "w cycles through all windows");
}

#[test]
fn equalize_and_resize() {
    let mut h = Harness::new("|a\n");
    h.keys(":sp<CR>5<C-w>+");
    assert_eq!(focus_area(&h).h, 16);
    h.keys("<C-w>=");
    assert_eq!(focus_area(&h).h, 11);
    h.keys("99<C-w>-");
    assert_eq!(
        focus_area(&h).h,
        2,
        "a window keeps one text row and its status line"
    );
    h.keys("<C-w>_");
    assert_eq!(focus_area(&h).h, 21);
    h.keys(":vsp<CR>10<C-w><lt>");
    assert_eq!(focus_area(&h).w, 29);
    h.keys("<C-w><bar>");
    assert_eq!(focus_area(&h).w, 78);
}

#[test]
fn only_and_close() {
    let mut h = Harness::new("|a\n");
    h.keys(":sp<CR>:vsp<CR>:only<CR>");
    assert_eq!(h.app.editor.views.len(), 1);
    h.keys(":sp<CR><C-w>c");
    assert_eq!(h.app.editor.views.len(), 1);
}

#[test]
fn move_window_to_edge() {
    let mut h = Harness::new("|a\n");
    h.keys(":vsp<CR><C-w>J");
    assert_eq!(focus_area(&h), Rect::new(0, 11, 80, 12));
}

#[test]
fn same_doc_two_views_independent_cursors() {
    let mut h = Harness::new("|a\nb\nc\n");
    h.keys(":sp<CR>G<C-w>j");
    assert_eq!(h.markup(), "|a\nb\nc\n");
    h.keys("<C-w>k");
    assert_eq!(h.markup(), "a\nb\n|c\n");
}

#[test]
fn edit_in_one_view_maps_other_views_cursor() {
    let mut h = Harness::new("a\nb\n|c\n");
    h.keys(":sp<CR>ggOnew<Esc><C-w>j");
    assert_eq!(h.markup(), "new\na\nb\n|c\n");
    h.keys("<C-w>kuu<C-w>j");
    assert_eq!(h.markup(), "a\nb\n|c\n", "undo in one view maps the other");
}

#[test]
fn new_and_vnew_open_empty_buffers() {
    let mut h = Harness::new("|a\n");
    h.keys(":new<CR>");
    assert_eq!(h.text(), "");
    assert_eq!(h.app.editor.views.len(), 2);
    h.keys(":vnew<CR>");
    assert_eq!(h.app.editor.views.len(), 3);
}

#[test]
fn split_with_file() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp/windows");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("other.txt");
    std::fs::write(&path, "other\n").expect("write");
    let mut h = Harness::new("|a\n");
    h.keys(&format!(":vsplit {}<CR>", path.display()));
    assert_eq!(h.text(), "other\n");
    h.keys("<C-w>l");
    assert_eq!(h.text(), "a\n");
}

#[test]
fn tiny_terminal_with_splits_no_panic() {
    let mut h = Harness::with_size("|a\nb\n", 6, 4);
    h.keys(":sp<CR>:sp<CR>:vsp<CR>:vsp<CR>:vsp<CR><C-w>j<C-w>l");
    for (w, height) in [(1, 1), (0, 0), (3, 2)] {
        h.app.backend_mut().resize(w, height);
        h.keys("");
    }
}

#[test]
fn splits_screen() {
    let mut h = Harness::with_size("|one\ntwo\n", 40, 10);
    h.keys(":sp<CR>:vsp<CR>j");
    h.assert_screen("p2_splits");
}

#[test]
fn headless_lays_out_before_the_keys() {
    let editor = lvi::editor::Editor::new(lvi::config::Config::default());
    let app = lvi::app::run_headless(editor, (80, 24), ":sp<CR><C-w>_").expect("valid keys");
    assert_eq!(app.editor.current().0.area.h, 21);
}
