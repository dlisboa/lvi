//! Several files on the command line (`vibi a b c`, `-O`, `-o`) and the
//! argument list (`:args`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use vibi::app::run_headless;
use vibi::config::Config;
use vibi::core::rect::Rect;
use vibi::editor::Editor;
use vibi::editor::layout::Dir;
use vibi::testing::harness::Harness;

/// The files a.txt, b.txt and c.txt in a new directory. Each holds its
/// own name.
fn three_files(name: &str) -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-tmp/args")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create dir");
    ["a", "b", "c"]
        .iter()
        .map(|n| {
            let path = dir.join(format!("{n}.txt"));
            fs::write(&path, format!("{n}{n}{n}\n")).expect("write");
            path
        })
        .collect()
}

/// An 80 × 24 headless app after `open_args`, with no keys.
fn opened(
    paths: &[PathBuf],
    split: Option<Dir>,
) -> vibi::app::App<vibi::term::backend::TestBackend> {
    let mut editor = Editor::new(Config::default());
    let _ = editor.open_args(paths, split);
    run_headless(editor, (80, 24), "").expect("valid keys")
}

/// The text of each window, in layout order, with its area.
fn windows(editor: &Editor) -> Vec<(String, Rect)> {
    editor
        .layout
        .views()
        .iter()
        .map(|id| {
            let view = &editor.views[id];
            (editor.docs[&view.doc].text.to_string(), view.area)
        })
        .collect()
}

fn names(editor: &Editor) -> Vec<String> {
    editor
        .docs
        .values()
        .filter_map(|d| d.path.as_deref())
        .filter_map(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn several_files_open_as_buffers() {
    let paths = three_files("buffers");
    let app = opened(&paths, None);
    assert_eq!(names(&app.editor), ["a.txt", "b.txt", "c.txt"]);
    assert_eq!(app.editor.views.len(), 1);
    assert_eq!(app.editor.current().1.text.to_string(), "aaa\n");
    assert!(!app.editor.show_start_screen);
}

#[test]
fn missing_file_opens_as_new_buffer() {
    let mut paths = three_files("missing");
    paths[1] = paths[1].with_file_name("new.txt");
    let app = opened(&paths, None);
    assert_eq!(names(&app.editor), ["a.txt", "new.txt", "c.txt"]);
}

#[test]
fn unreadable_file_gives_error_and_others_open() {
    let mut paths = three_files("unreadable");
    paths[0] = paths[0].parent().expect("dir").to_path_buf();
    let mut editor = Editor::new(Config::default());
    let result = editor.open_args(&paths, None);
    assert!(
        result.as_ref().is_err_and(|e| e.contains("is a directory")),
        "{result:?}"
    );
    assert_eq!(names(&editor), ["b.txt", "c.txt"]);
    assert_eq!(
        editor.current().1.text.to_string(),
        "bbb\n",
        "the first file that opens"
    );
}

#[test]
fn big_o_splits_side_by_side_in_order() {
    let paths = three_files("vertical");
    let app = opened(&paths, Some(Dir::Vertical));
    let windows = windows(&app.editor);
    let texts: Vec<&str> = windows.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(texts, ["aaa\n", "bbb\n", "ccc\n"]);
    let xs: Vec<u16> = windows.iter().map(|(_, r)| r.x).collect();
    assert!(xs.is_sorted() && xs[0] == 0, "{xs:?}");
    let widths: Vec<u16> = windows.iter().map(|(_, r)| r.w).collect();
    assert!(
        widths.iter().max().unwrap() - widths.iter().min().unwrap() <= 1,
        "{widths:?}"
    );
    assert!(windows.iter().all(|(_, r)| r.y == 0), "one row of windows");
    assert_eq!(
        app.editor.focus,
        app.editor.layout.views()[0],
        "focus on the leftmost"
    );
}

#[test]
fn small_o_splits_one_above_the_other() {
    let paths = three_files("horizontal");
    let app = opened(&paths[..2], Some(Dir::Horizontal));
    let windows = windows(&app.editor);
    assert_eq!(windows.len(), 2);
    assert_eq!(windows[0].0, "aaa\n");
    assert_eq!(windows[1].0, "bbb\n");
    assert_eq!(windows[0].1.y, 0);
    assert!(windows[1].1.y > windows[0].1.y);
    assert!(windows[0].1.h.abs_diff(windows[1].1.h) <= 1, "{windows:?}");
    assert_eq!(
        app.editor.focus,
        app.editor.layout.views()[0],
        "focus on the top"
    );
}

#[test]
fn split_with_one_file_opens_it_normally() {
    let paths = three_files("one");
    let app = opened(&paths[..1], Some(Dir::Vertical));
    assert_eq!(app.editor.views.len(), 1);
    assert_eq!(app.editor.current().1.text.to_string(), "aaa\n");
}

#[test]
fn args_command_opens_files_and_lists_them() {
    let paths = three_files("ex");
    let mut h = Harness::new("");
    let list: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    h.keys(&format!(":args {}<CR>", list.join(" ")));
    assert_eq!(h.text(), "aaa\n");
    assert_eq!(names(&h.app.editor), ["a.txt", "b.txt", "c.txt"]);
    h.keys(":b b.txt<CR>:args<CR>");
    assert_eq!(
        h.message().unwrap_or_default(),
        format!("{} [{}] {}", list[0], list[1], list[2])
    );
}

#[test]
fn args_command_expands_home() {
    let home = PathBuf::from(std::env::var_os("HOME").expect("HOME is set"));
    let mut h = Harness::new("");
    h.keys(":args ~/vibi-args-test-missing.txt<CR>");
    assert_eq!(
        h.app.editor.current().1.path.as_deref(),
        Some(home.join("vibi-args-test-missing.txt").as_path()),
        "a new buffer; no file is written"
    );
}

#[test]
fn args_without_list_is_empty() {
    let mut h = Harness::new("");
    h.keys(":args<CR>");
    assert_eq!(h.message().as_deref(), Some("The argument list is empty"));
}

fn binary() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_vibi"))
}

#[test]
fn headless_accepts_several_files_and_split_flags() {
    let paths = three_files("headless");
    let out = Command::new(binary())
        .current_dir(paths[0].parent().expect("dir"))
        .args([
            "--headless",
            "--size",
            "60x10",
            "-O",
            "a.txt",
            "b.txt",
            "c.txt",
        ])
        .args(["--keys", ":args<CR>", "--print-screen"])
        .output()
        .expect("run headless");
    assert!(out.status.success(), "{out:?}");
    let screen = String::from_utf8_lossy(&out.stdout);
    let first = screen.lines().next().unwrap_or_default();
    assert!(
        first.contains("aaa") && first.contains("bbb") && first.contains("ccc"),
        "{screen}"
    );
    assert!(screen.contains("[a.txt] b.txt c.txt"), "{screen}");
}

#[test]
fn headless_small_o_and_startuptime() {
    let paths = three_files("headless_o");
    let log = paths[0].with_file_name("startup.log");
    let out = Command::new(binary())
        .arg("--startuptime")
        .arg(&log)
        .args(["--headless", "--size", "40x12", "-o"])
        .args(&paths[..2])
        .arg("--print-screen")
        .output()
        .expect("run headless");
    assert!(out.status.success(), "{out:?}");
    let screen = String::from_utf8_lossy(&out.stdout);
    let rows: Vec<&str> = screen.lines().collect();
    assert!(rows[0].contains("aaa"), "{screen}");
    assert!(rows.iter().skip(2).any(|r| r.contains("bbb")), "{screen}");
    assert!(log.exists(), "the startup log is written");
}

#[test]
fn args_command_keeps_the_window_sizes() {
    let paths = three_files("sizes");
    let mut h = Harness::new("");
    h.keys(":sp<CR><C-w>_");
    let before = h.app.editor.current().0.area;
    h.keys(&format!(":args {}<CR>", paths[0].display()));
    assert_eq!(h.app.editor.current().0.area, before);
    assert_eq!(h.text(), "aaa\n");
}
