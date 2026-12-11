//! Screen tests: render an `Editor` into a surface and check the result.
//!
//! The snapshot files are in `tests/snapshots/`. Run with
//! `UPDATE_SNAPSHOTS=1` to rewrite them, then review the diff.

use lvi::config::Config;
use lvi::core::changeset::ChangeSet;
use lvi::core::cursor::Cursors;
use lvi::editor::Editor;
use lvi::testing::render_editor;
use lvi::testing::snapshot::assert_screen;

fn editor(text: &str) -> Editor {
    Editor::with_text(Config::default(), text)
}

/// `count` lines: `"{prefix} {n}\n"` for n from 1.
fn numbered_lines(count: usize, prefix: &str) -> String {
    (1..=count)
        .map(|n| format!("{prefix} {n}\n"))
        .collect::<Vec<_>>()
        .concat()
}

fn rows(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

#[test]
fn renders_file_with_gutter_and_status() {
    let mut ed = editor("fn main() {\n    println!(\"hi\");\n}\n");
    let (screen, cursor) = render_editor(&mut ed, 40, 8);
    assert_screen("p1_basic", &screen, cursor);
}

#[test]
fn tilde_after_eof() {
    let mut ed = editor("a\nb\n");
    let (screen, _) = render_editor(&mut ed, 20, 6);
    let rows = rows(&screen.to_text());
    assert_eq!(rows[0], "  1 a");
    assert_eq!(rows[1], "  2 b");
    assert_eq!(rows[2], "    ~");
    assert_eq!(rows[3], "    ~");
}

#[test]
fn status_shows_mode_name_and_position() {
    let mut ed = editor("hello\nworld\n");
    ed.current_mut().0.cursors = Cursors::single(8);
    let (screen, _) = render_editor(&mut ed, 40, 5);
    let status = rows(&screen.to_text())[3].clone();
    assert!(status.contains("NOR"), "{status}");
    assert!(status.contains("[No Name]"), "{status}");
    assert!(status.contains("2:3"), "{status}");
}

#[test]
fn modified_flag_in_status() {
    let mut ed = editor("abc\n");
    let (view, doc) = ed.current_mut();
    let cs = ChangeSet::insert(doc.text.len_chars(), 0, "x");
    doc.apply(cs, &mut view.cursors);
    let (screen, _) = render_editor(&mut ed, 40, 4);
    assert!(rows(&screen.to_text())[2].contains("[+]"));
}

#[test]
fn wide_chars_render_and_cursor_column() {
    let mut ed = editor("日本x\n");
    ed.current_mut().0.cursors = Cursors::single(2);
    let (screen, cursor) = render_editor(&mut ed, 20, 4);
    assert_eq!(rows(&screen.to_text())[0], "  1 日本x");
    assert_eq!(cursor.pos, Some((8, 0)), "gutter 4 + two wide chars");
}

#[test]
fn tabs_and_control_chars_are_expanded() {
    let mut ed = editor("\tx\u{1}y\n");
    let (screen, _) = render_editor(&mut ed, 20, 4);
    assert_eq!(rows(&screen.to_text())[0], "  1     x^Ay");
}

#[test]
fn horizontal_scroll_keeps_cursor_visible() {
    let line: String = (0u8..200).map(|i| char::from(b'a' + i % 26)).collect();
    let mut ed = editor(&format!("{line}\n"));
    ed.current_mut().0.cursors = Cursors::single(150);
    let (_, cursor) = render_editor(&mut ed, 40, 4);
    let (x, y) = cursor.pos.expect("cursor visible");
    assert!((4..40).contains(&x) && y == 0, "cursor at {x},{y}");
}

#[test]
fn vertical_scroll_keeps_scrolloff() {
    let text = numbered_lines(100, "line");
    let mut ed = editor(&text);
    let pos = ed.current().1.text.line_to_char(50);
    ed.current_mut().0.cursors = Cursors::single(pos);
    let (_, cursor) = render_editor(&mut ed, 40, 12);
    let (_, y) = cursor.pos.expect("cursor visible");
    assert!(
        y <= 10 - 5,
        "scrolloff 5 keeps 5 lines below the cursor, y = {y}"
    );
}

#[test]
fn tiny_terminal_does_not_panic() {
    let text = numbered_lines(50, "日本 line\twith tab");
    for (w, h) in [(0, 0), (1, 1), (10, 3), (3, 10), (200, 1), (2, 2), (5, 1)] {
        let mut ed = editor(&text);
        ed.current_mut().0.cursors = Cursors::single(300);
        let (_, cursor) = render_editor(&mut ed, w, h);
        if let Some((x, y)) = cursor.pos {
            assert!(
                x < w.max(1) && y < h.max(1),
                "cursor {x},{y} outside {w}x{h}"
            );
        }
    }
}
