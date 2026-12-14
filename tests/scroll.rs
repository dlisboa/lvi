//! Scroll commands: half and full pages, line scrolls, and z commands.

use vibi::testing::harness::Harness;

/// A 100-line buffer on an 80 × 24 screen: 22 text rows.
fn hundred_lines() -> Harness {
    let text: String = (1..=100)
        .map(|i| format!("line {i}\n"))
        .collect::<Vec<_>>()
        .concat();
    Harness::new(&format!("|{text}"))
}

fn cursor_line(h: &Harness) -> usize {
    let (view, doc) = h.app.editor.current();
    doc.text.char_to_line(view.cursors.primary().pos)
}

fn top(h: &Harness) -> usize {
    h.app.editor.current().0.top_line
}

#[test]
fn ctrl_d_half_page_moves_cursor() {
    let mut h = hundred_lines();
    h.keys("<C-d>");
    assert_eq!(top(&h), 11);
    assert_eq!(
        cursor_line(&h),
        16,
        "the cursor moves 11 lines, then scrolloff keeps it 5 lines from the top"
    );
    h.keys("<C-u>");
    assert_eq!(top(&h), 0);
}

#[test]
fn ctrl_d_at_end_stops() {
    let mut h = hundred_lines();
    h.keys("G<C-d>");
    assert_eq!(cursor_line(&h), 99);
}

#[test]
fn ctrl_f_and_ctrl_b() {
    let mut h = hundred_lines();
    h.keys("<C-f>");
    assert_eq!(top(&h), 20);
    h.keys("<C-b>");
    assert_eq!(top(&h), 0);
}

#[test]
fn ctrl_e_keeps_cursor_in_view() {
    let mut h = hundred_lines();
    h.keys("<C-e>");
    assert_eq!(top(&h), 1);
    assert_eq!(cursor_line(&h), 6);
    h.keys("3<C-y>");
    assert_eq!(top(&h), 0);
}

#[test]
fn ctrl_y_moves_cursor_up_when_needed() {
    let mut h = hundred_lines();
    h.keys("50Gzt<C-y>");
    assert_eq!(top(&h), 43);
    assert_eq!(
        cursor_line(&h),
        49,
        "the cursor stays 5 lines above the bottom"
    );
}

#[test]
fn zz_zt_zb() {
    let mut h = hundred_lines();
    h.keys("50Gzz");
    assert_eq!(top(&h), 39);
    h.keys("zt");
    assert_eq!(top(&h), 44);
    h.keys("zb");
    assert_eq!(top(&h), 33);
    assert_eq!(cursor_line(&h), 49);
}
