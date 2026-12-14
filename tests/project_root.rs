//! The project root: the file picker and the grep picker search from it.
//!
//! Each test builds a directory tree under the temp directory, outside
//! the repository, so no `.git` of lvi itself is found.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use lvi::testing::harness::Harness;

/// A new, empty directory under the temp directory for one test.
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lvi-project-root-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("create dir");
    fs::write(path, text).expect("write file");
}

/// A harness that started with `file`, as `lvi FILE` does.
fn start_with(file: &Path) -> Harness {
    let mut h = Harness::with_size("", 100, 24);
    h.app.editor.set_root_from(Some(file));
    let opened = h.app.editor.open_path(file);
    assert!(opened.is_ok(), "{opened:?}");
    h
}

/// A tree with `proj/.git/`, files in `proj`, and a decoy file above it.
fn git_tree(name: &str) -> (PathBuf, PathBuf) {
    let t = temp(name);
    fs::create_dir_all(t.join("proj/.git")).expect("create .git");
    write(&t.join("proj/top.txt"), "top\n");
    write(&t.join("proj/a/b/deep.txt"), "needle_in_git_tree\n");
    write(&t.join("outer.txt"), "needle_in_git_tree\n");
    (t.clone(), t.join("proj/a/b/deep.txt"))
}

#[test]
fn the_file_picker_lists_files_from_the_git_root() {
    let (t, deep) = git_tree("files");
    let mut h = start_with(&deep);
    assert_eq!(h.app.editor.root, t.join("proj"));
    h.keys("<Space>f");
    let screen = h.screen();
    assert!(screen.contains("a/b/deep.txt"), "{screen}");
    assert!(screen.contains("top.txt"), "{screen}");
    assert!(!screen.contains("outer.txt"), "{screen}");
    assert!(!screen.contains("Cargo.toml"), "{screen}");
}

#[test]
fn grep_searches_from_the_git_root() {
    let (_t, deep) = git_tree("grep");
    let mut h = start_with(&deep);
    h.keys(":grep needle_in_git_tree<CR>");
    let screen = h.screen();
    assert!(screen.contains("a/b/deep.txt:1:1"), "{screen}");
    assert!(!screen.contains("outer.txt"), "{screen}");
}

#[test]
fn a_child_of_config_is_the_root() {
    let t = temp("config");
    let init = t.join(".config/app/lua/x/init.lua");
    write(&init, "needle_in_config\n");
    write(&t.join(".config/app/other.lua"), "other\n");
    write(&t.join(".config/sibling.lua"), "needle_in_config\n");
    let mut h = start_with(&init);
    assert_eq!(h.app.editor.root, t.join(".config/app"));
    h.keys("<Space>f");
    let screen = h.screen();
    assert!(screen.contains("lua/x/init.lua"), "{screen}");
    assert!(screen.contains("other.lua"), "{screen}");
    assert!(!screen.contains("sibling.lua"), "{screen}");
    h.keys("<Esc><Space>/needle_in_config");
    let screen = h.screen();
    assert!(screen.contains("lua/x/init.lua:1:1"), "{screen}");
    assert!(!screen.contains("sibling.lua"), "{screen}");
}

#[test]
fn opening_another_file_keeps_the_root() {
    let (t, deep) = git_tree("keep");
    let mut h = start_with(&deep);
    h.keys(&format!(":e {}<CR>", t.join("outer.txt").display()));
    assert_eq!(h.app.editor.current().1.display_name(), "outer.txt");
    assert_eq!(h.app.editor.root, t.join("proj"));
}

#[test]
fn the_binary_finds_the_root_of_its_file_argument() {
    let (_t, deep) = git_tree("binary");
    let out = Command::new(env!("CARGO_BIN_EXE_lvi"))
        .arg("--headless")
        .args(["--size", "100x24", "--keys", "<Space>f", "--print-screen"])
        .arg(&deep)
        .output()
        .expect("run lvi");
    let screen = String::from_utf8_lossy(&out.stdout);
    assert!(screen.contains("a/b/deep.txt"), "{screen}");
    assert!(!screen.contains("outer.txt"), "{screen}");
    assert!(!screen.contains("Cargo.toml"), "{screen}");
}
