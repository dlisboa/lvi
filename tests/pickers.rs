//! Fuzzy picker tests and snapshot (Task 3.6).

use std::borrow::Cow;
use std::path::PathBuf;
use std::time::Instant;

use lvi::editor::Editor;
use lvi::editor::lsp_state::{Diagnostic, Severity};
use lvi::testing::harness::Harness;
use lvi::ui::compositor::Component;
use lvi::ui::picker::{Open, Picker, PickerItem, PreviewTarget};

#[derive(Debug, Clone)]
struct TestItem {
    label: String,
    path: Option<PathBuf>,
}

impl PickerItem for TestItem {
    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.label)
    }

    fn preview(&self) -> Option<PreviewTarget> {
        self.path.as_ref().map(|p| PreviewTarget::File {
            path: p.clone(),
            line: 0,
        })
    }

    fn on_accept(&self, ed: &mut Editor, how: Open) {
        if let Some(path) = &self.path {
            let _ = match how {
                Open::Current => ed.open_path(path),
                Open::Split => {
                    ed.split(lvi::editor::layout::Dir::Horizontal, None);
                    ed.open_path(path)
                }
                Open::VSplit => {
                    ed.split(lvi::editor::layout::Dir::Vertical, None);
                    ed.open_path(path)
                }
            };
        } else {
            ed.set_info(format!("picked:{}:{how:?}", self.label));
        }
    }
}

#[test]
fn picker_filters_and_accepts() {
    let mut h = Harness::with_size("|a\n", 72, 18);
    let items = vec![
        TestItem {
            label: "src/main.rs".into(),
            path: None,
        },
        TestItem {
            label: "src/fuzzy.rs".into(),
            path: None,
        },
        TestItem {
            label: "docs/README.md".into(),
            path: None,
        },
    ];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.keys("fuz<CR>");
    assert!(!h.app.layers.has("picker"));
    assert_eq!(h.message().as_deref(), Some("picked:src/fuzzy.rs:Current"));
}

#[test]
fn picker_vsplit_open() {
    let mut h = Harness::with_size("|a\n", 72, 18);
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.rs");
    let items = vec![TestItem {
        label: "tests/fixtures/sample.rs".into(),
        path: Some(sample),
    }];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.keys("<C-v>");
    assert!(!h.app.layers.has("picker"));
    assert_eq!(h.app.editor.views.len(), 2, "opened in a vertical split");
    assert_eq!(h.app.editor.current().1.display_name(), "sample.rs");
}

#[test]
fn picker_sources_buffers_diagnostics_commands_and_grep() {
    let mut h = Harness::with_size("|fn alpha() {}\nfn beta() {}\n", 72, 18);
    h.app.editor.current_mut().1.diagnostics.push(Diagnostic {
        range: (0, 2),
        severity: Severity::Error,
        message: "bad token".into(),
        source: None,
        code: None,
    });
    h.keys("<Space>d");
    assert!(h.app.layers.has("picker"), "diagnostics picker opens");
    assert!(h.screen().contains("bad token"));
    h.keys("<Esc>");
    assert!(!h.app.layers.has("picker"));

    h.keys("<Space>b");
    assert!(h.app.layers.has("picker"), "buffer picker opens");
    h.keys("<Esc>");

    h.keys(":grep word_counts<CR>");
    assert!(h.app.layers.has("picker"), ":grep opens picker");
    assert!(h.screen().contains("sample.rs"));
    h.keys("<Esc>");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timing check runs in release mode")]
fn picker_100k_items_under_16ms() {
    let items: Vec<TestItem> = (0..100_000)
        .map(|i| TestItem {
            label: format!("src/module_{}/component_{}.rs", i / 100, i % 100),
            path: None,
        })
        .collect();
    let mut picker = Picker::new("files", items);
    let mut editor = Editor::with_text(lvi::config::Config::default(), "a\n");
    for ch in "mod_42 comp".chars() {
        let key = lvi::input::key::KeyEvent::char(ch);
        picker.handle_key(key, &mut editor);
    }
    let start = Instant::now();
    picker.handle_key(lvi::input::key::KeyEvent::char('5'), &mut editor);
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 16,
        "100k incremental filter took {elapsed:?}"
    );
}

#[test]
fn p3_file_picker_snapshot() {
    let mut h = Harness::with_size("|fn main() {}\n", 76, 18);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let items = vec![
        TestItem {
            label: "tests/fixtures/sample.rs".into(),
            path: Some(root.join("tests/fixtures/sample.rs")),
        },
        TestItem {
            label: "tests/fixtures/hello.txt".into(),
            path: Some(root.join("tests/fixtures/hello.txt")),
        },
    ];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.keys("sam");
    h.assert_screen("p3_file_picker");
}

#[test]
fn preview_underlines_the_target_line() {
    use lvi::ui::style::Modifiers;
    let mut h = Harness::with_size("|a\n", 100, 24);
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.rs");
    let items = vec![TestItem {
        label: "tests/fixtures/sample.rs".into(),
        path: Some(sample),
    }];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.app.render().expect("render");
    let screen = &h.app.backend().screen;
    let mut rows = std::collections::BTreeSet::new();
    for y in 0..24 {
        for x in 0..100 {
            let cell = screen.get(x, y).expect("cell");
            if cell.style.mods.contains(Modifiers::UNDERLINE) {
                rows.insert(y);
            }
        }
    }
    assert_eq!(rows.len(), 1, "one underlined row: {rows:?}");
}

#[test]
fn left_and_right_scroll_the_list_sideways() {
    let mut h = Harness::with_size("|a\n", 100, 24);
    let long = format!("start {} END_OF_LABEL", "x".repeat(60));
    let items = vec![TestItem {
        label: long,
        path: None,
    }];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.app.render().expect("render");
    assert!(!h.screen().contains("END_OF_LABEL"), "cut at the pane edge");
    h.keys("<Right><Right><Right><Right><Right><Right>");
    assert!(h.screen().contains("END_OF_LABEL"), "scrolled to the end");
    assert!(!h.screen().contains("start"), "the start is scrolled away");
    h.keys("<Right><Right><Right>");
    assert!(
        h.screen().contains("END_OF_LABEL"),
        "no scroll past the end"
    );
    h.keys("<Left><Left><Left><Left><Left><Left><Left><Left><Left><Left><Left>");
    assert!(h.screen().contains("start"), "back at the start");
    h.keys("<Right>x");
    assert!(h.screen().contains("start"), "typing resets the scroll");
}

#[test]
fn preview_shows_line_numbers() {
    let mut h = Harness::with_size("|a\n", 100, 24);
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.rs");
    let items = vec![TestItem {
        label: "tests/fixtures/sample.rs".into(),
        path: Some(sample),
    }];
    h.app.layers.push(Box::new(Picker::new("files", items)));
    h.app.render().expect("render");
    let screen = h.screen();
    assert!(
        screen
            .lines()
            .any(|l| l.contains("│  1 ") || l.contains("│  2 ")),
        "{screen}"
    );
}

#[test]
fn diagnostics_picker_colors_each_row_by_severity() {
    let mut h = Harness::with_size("|fn alpha() {}\nfn beta() {}\n", 100, 18);
    for (severity, message) in [
        (Severity::Error, "err_msg"),
        (Severity::Warning, "warn_msg"),
        (Severity::Hint, "hint_msg"),
    ] {
        h.app.editor.current_mut().1.diagnostics.push(Diagnostic {
            range: (0, 2),
            severity,
            message: message.into(),
            source: None,
            code: None,
        });
    }
    h.keys("<Space>d");
    h.app.render().expect("render");
    let theme = h.app.editor.config.theme.clone();
    let screen = h.screen();
    let screen_cell = |needle: &str| {
        let (y, line) = screen
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(needle))
            .unwrap_or_else(|| panic!("{needle} on screen:\n{screen}"));
        let x = line.find(needle).expect("column");
        let cell = h
            .app
            .backend()
            .screen
            .get(u16::try_from(x).expect("x"), u16::try_from(y).expect("y"))
            .expect("cell");
        cell.style.fg
    };
    assert_eq!(screen_cell("err_msg"), theme.diagnostic_error.fg);
    assert_eq!(screen_cell("warn_msg"), theme.diagnostic_warning.fg);
    assert_eq!(screen_cell("hint_msg"), theme.message_info.fg);
}

#[test]
fn space_slash_opens_a_live_grep_that_is_not_filtered() {
    let mut h = Harness::with_size("|a\n", 100, 24);
    h.keys("<Space>/");
    assert!(h.app.layers.has("picker"), "the grep picker opens at once");
    assert_eq!(h.app.editor.mode, lvi::editor::mode::Mode::Normal);
    h.keys("word_counts");
    let screen = h.screen();
    assert!(screen.contains("sample.rs"), "{screen}");
    // A fuzzy filter would match these letters in order. A search does not.
    h.keys("_zzzz_not_there");
    assert!(h.screen().contains("0/0"), "{}", h.screen());
    h.keys("<C-u>word_counts");
    assert!(
        h.screen().contains("sample.rs"),
        "a new query searches again"
    );
}
