//! The project root of each document: the file picker and the grep
//! picker search from the root of the focused document.
//!
//! Each test builds a directory tree under the temp directory, outside
//! the repository, so no `.git` of vibi itself is found. The tests that
//! need a given working directory run the binary in it, because the
//! working directory is global to the test process.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use vibi::testing::harness::Harness;

/// A new, empty directory under the temp directory for one test. The
/// path has no symlinks, so it is equal to what `:pwd` prints.
fn temp(name: &str) -> PathBuf {
    let base = fs::canonicalize(std::env::temp_dir()).expect("the temp directory");
    let dir = base.join(format!("vibi-project-root-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("create dir");
    fs::write(path, text).expect("write file");
}

/// A harness that started with `file`, as `vibi FILE` does.
fn start_with(file: &Path) -> Harness {
    let mut h = Harness::with_size("", 100, 24);
    let opened = h.app.editor.open_path(file);
    assert!(opened.is_ok(), "{opened:?}");
    h
}

/// The screen of `vibi --headless` with `keys` and `files`, run in `cwd`.
/// The screen is wide, so the message line shows a long path in full.
fn run_in(cwd: &Path, keys: &str, files: &[&Path]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_vibi"))
        .current_dir(cwd)
        .arg("--headless")
        .args(["--size", "240x24", "--keys", keys, "--print-screen"])
        .args(files)
        .output()
        .expect("run vibi");
    String::from_utf8_lossy(&out.stdout).into_owned()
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

/// A Rails app: only `yello-study` has `.git`.
fn rails_tree(name: &str) -> PathBuf {
    let t = temp(name);
    let app = t.join("yello-study");
    fs::create_dir_all(app.join(".git")).expect("create .git");
    write(&app.join("Gemfile"), "source \"https://rubygems.org\"\n");
    write(&app.join("app/models/user.rb"), "class User\nend\n");
    write(&app.join("config/routes.rb"), "Rails.application.routes\n");
    app
}

#[test]
fn the_file_picker_lists_files_from_the_git_root() {
    let (t, deep) = git_tree("files");
    let mut h = start_with(&deep);
    assert_eq!(h.app.editor.project_root(), t.join("proj"));
    assert_eq!(h.app.editor.current().1.root, Some(t.join("proj")));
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
    assert_eq!(h.app.editor.project_root(), t.join(".config/app"));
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
fn an_nvim_ftplugin_has_the_nvim_directory_as_root() {
    let t = temp("nvim");
    let nvim = t.join(".config/nvim");
    let ftplugin = nvim.join("after/ftplugin/c.vim");
    write(&ftplugin, "setlocal sw=8\n");
    write(&nvim.join("init.lua"), "vim.o.number = true\n");
    write(&t.join(".config/git/config"), "[user]\n");
    let mut h = start_with(&ftplugin);
    assert_eq!(h.app.editor.project_root(), nvim);
    h.keys("<Space>f");
    let screen = h.screen();
    assert!(screen.contains("after/ftplugin/c.vim"), "{screen}");
    assert!(screen.contains("init.lua"), "{screen}");
    assert!(!screen.contains("git/config"), "{screen}");
}

#[test]
fn each_document_keeps_its_own_root() {
    let t = temp("two");
    for name in ["alpha", "beta"] {
        fs::create_dir_all(t.join(name).join(".git")).expect("create .git");
        write(&t.join(name).join(format!("{name}_only.txt")), "x\n");
    }
    let mut h = start_with(&t.join("alpha/alpha_only.txt"));
    h.keys(&format!(
        ":e {}<CR>",
        t.join("beta/beta_only.txt").display()
    ));
    assert_eq!(h.app.editor.project_root(), t.join("beta"));
    h.keys("<Space>f");
    let screen = h.screen();
    assert!(screen.contains("beta_only.txt"), "{screen}");
    assert!(!screen.contains("alpha_only.txt"), "{screen}");
    h.keys("<Esc><C-^>");
    assert_eq!(h.app.editor.project_root(), t.join("alpha"));
    h.keys("<Space>f");
    // The message line still names the last opened file, so look at the
    // rows of the picker only.
    let screen = h.screen();
    let rows: Vec<&str> = screen.lines().filter(|l| l.contains('│')).collect();
    let rows = rows.join("\n");
    assert!(rows.contains("alpha_only.txt"), "{screen}");
    assert!(!rows.contains("beta_only.txt"), "{screen}");
}

#[test]
fn opening_another_file_does_not_change_the_first_root() {
    let (t, deep) = git_tree("keep");
    let mut h = start_with(&deep);
    h.keys(&format!(":e {}<CR>", t.join("outer.txt").display()));
    assert_eq!(h.app.editor.current().1.display_name(), "outer.txt");
    h.keys("<C-^>");
    assert_eq!(h.app.editor.current().1.display_name(), "deep.txt");
    assert_eq!(h.app.editor.project_root(), t.join("proj"));
}

#[test]
fn the_binary_finds_the_root_of_its_file_argument() {
    let (t, deep) = git_tree("binary");
    let screen = run_in(&t, "<Space>f", &[&deep]);
    assert!(screen.contains("a/b/deep.txt"), "{screen}");
    assert!(!screen.contains("outer.txt"), "{screen}");
    assert!(!screen.contains("Cargo.toml"), "{screen}");
}

#[test]
fn a_rails_file_searches_the_app_but_keeps_the_working_directory() {
    let app = rails_tree("rails");
    let config = app.join("config");
    let routes = config.join("routes.rb");
    let screen = run_in(&config, "<Space>f", &[&routes]);
    assert!(screen.contains("app/models/user.rb"), "{screen}");
    assert!(screen.contains("Gemfile"), "{screen}");
    let screen = run_in(&config, ":pwd<CR>", &[&routes]);
    assert!(screen.contains(&config.display().to_string()), "{screen}");
    assert!(
        !screen.contains(&format!("{}\n", app.display())),
        "{screen}"
    );
}

#[test]
fn a_relative_file_name_finds_the_same_root() {
    let app = rails_tree("relative");
    let screen = run_in(&app.join("config"), "<Space>f", &[Path::new("routes.rb")]);
    assert!(screen.contains("app/models/user.rb"), "{screen}");
}

#[test]
fn an_unnamed_buffer_walks_up_from_the_working_directory() {
    let (t, _deep) = git_tree("unnamed");
    let screen = run_in(&t.join("proj/a"), "<Space>f", &[]);
    assert!(screen.contains("top.txt"), "{screen}");
    assert!(!screen.contains("outer.txt"), "{screen}");
}

#[test]
fn a_file_with_no_project_uses_the_working_directory_at_open() {
    let t = temp("nomatch");
    write(&t.join("cwd/in_cwd.txt"), "x\n");
    write(&t.join("elsewhere/f.txt"), "x\n");
    let screen = run_in(&t.join("cwd"), "<Space>f", &[&t.join("elsewhere/f.txt")]);
    assert!(screen.contains("in_cwd.txt"), "{screen}");
}

#[test]
fn cd_does_not_change_the_root_of_a_document() {
    let (t, deep) = git_tree("cd");
    write(&t.join("other/other_only.txt"), "x\n");
    let keys = format!(":cd {}<CR><Space>f", t.join("other").display());
    let screen = run_in(&t, &keys, &[&deep]);
    assert!(screen.contains("top.txt"), "{screen}");
    assert!(!screen.contains("other_only.txt"), "{screen}");
}
