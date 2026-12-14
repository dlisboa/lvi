//! `agent::worktree` on real temporary git repositories.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use lvi::agent::worktree::{apply, changes, create, keep, remove};
use lvi::editor::tasks::TaskId;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A new directory outside the repository of lvi, so that git does not
/// find the `.git` of lvi.
fn outside(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lvi-tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a test directory");
    dir
}

/// A repository with one commit: `a.txt` = "one\ntwo\nthree\n".
fn repo(name: &str) -> PathBuf {
    let dir = outside(name);
    git(&dir, &["init", "-q"]);
    fs::write(dir.join("a.txt"), "one\ntwo\nthree\n").expect("write");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "first"]);
    dir
}

#[test]
fn create_changes_and_apply() {
    let root = repo("wt-apply");
    let wt = create(&root, TaskId(3)).expect("a worktree");
    assert!(wt.path.join("a.txt").exists());
    assert!(wt.branch.starts_with("lvi/task-3-"));
    assert!(!root.join("b.txt").exists());
    fs::write(wt.path.join("a.txt"), "one\nTWO\nthree\n").expect("agent edit");
    fs::write(wt.path.join("b.txt"), "new\n").expect("agent file");
    let (files, diff) = changes(&wt).expect("changes");
    assert_eq!(
        files,
        [('M', "a.txt".to_string()), ('A', "b.txt".to_string())]
    );
    assert!(diff.contains("-two") && diff.contains("+TWO") && diff.contains("+new"));
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        "one\ntwo\nthree\n"
    );
    apply(&wt, false).expect("applies");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        "one\nTWO\nthree\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("b.txt")).expect("read"),
        "new\n"
    );
    assert_eq!(
        git(&root, &["diff", "--cached", "--name-only"]),
        "",
        "nothing is staged"
    );
}

#[test]
fn a_diverged_tree_needs_three_way() {
    let root = repo("wt-3way");
    let wt = create(&root, TaskId(1)).expect("a worktree");
    fs::write(wt.path.join("a.txt"), "one\ntwo\nTHREE\n").expect("agent edit");
    fs::write(root.join("a.txt"), "ONE\ntwo\nthree\n").expect("user edit");
    git(&root, &["commit", "-q", "-am", "user change"]);
    changes(&wt).expect("changes");
    let err = apply(&wt, false).expect_err("the plain patch does not fit");
    assert!(err.starts_with("E908"), "{err}");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        "ONE\ntwo\nthree\n"
    );
    apply(&wt, true).expect("a three-way merge");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        "ONE\ntwo\nTHREE\n"
    );
}

#[test]
fn remove_deletes_the_directory_and_the_branch() {
    let root = repo("wt-remove");
    let wt = create(&root, TaskId(2)).expect("a worktree");
    remove(&wt).expect("removes");
    assert!(!wt.path.exists());
    assert_eq!(git(&root, &["branch", "--list", &wt.branch]), "");
}

#[test]
fn keep_commits_to_the_branch_and_removes_the_directory() {
    let root = repo("wt-keep");
    let wt = create(&root, TaskId(2)).expect("a worktree");
    fs::write(wt.path.join("c.txt"), "kept\n").expect("agent file");
    keep(&wt, "lvi task 2: add c").expect("keeps");
    assert!(!wt.path.exists());
    assert_eq!(
        git(&root, &["show", &format!("{}:c.txt", wt.branch)]),
        "kept\n"
    );
}

#[test]
fn an_empty_patch_and_a_bad_repository() {
    let root = repo("wt-empty");
    let wt = create(&root, TaskId(1)).expect("a worktree");
    assert!(
        apply(&wt, false)
            .expect_err("no change")
            .starts_with("E907")
    );
    let plain = outside("wt-plain");
    assert!(
        create(&plain, TaskId(1))
            .expect_err("no repo")
            .starts_with("E900")
    );
    let fresh = outside("wt-nocommit");
    git(&fresh, &["init", "-q"]);
    assert!(
        create(&fresh, TaskId(1))
            .expect_err("no commit")
            .starts_with("E900")
    );
}
