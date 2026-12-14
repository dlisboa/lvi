//! `git worktree` for tasks with `Isolation::Worktree`.
//!
//! ```text
//! create   git worktree add -b lvi/task-<id>-<time> <git dir>/lvi/tasks/<id>-<time> HEAD
//! changes  git add -A; git diff --cached <base>      (in the worktree)
//! apply    git diff --cached --binary <base>  |  git apply [--3way]   (in the root)
//! remove   git worktree remove --force; git branch -D
//! keep     git commit in the worktree; git worktree remove   (the branch stays)
//! ```
//!
//! The worktree starts at `HEAD`, so it has not the uncommitted changes of
//! the main working tree. The time in the names keeps a branch of an
//! older session from clashing with a new one. Every function runs the
//! `git` program and reports a failure as the first line of its stderr.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::editor::tasks::{TaskId, WorktreeInfo};

/// Run `git args` in `dir`. Return the stdout, or the first line of the
/// stderr if git fails.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(why.lines().next().unwrap_or("git failed").to_string())
}

/// Make the worktree of task `id` for the repository around `dir`.
///
/// # Errors
///
/// Returns `E900` outside a git repository or without a commit, or the
/// message of git.
pub fn create(dir: &Path, id: TaskId) -> Result<WorktreeInfo, String> {
    let no_repo = |_| "E900: no git repository for worktree isolation".to_string();
    let root = git(dir, &["rev-parse", "--show-toplevel"]).map_err(no_repo)?;
    let root = Path::new(root.trim());
    let base = git(root, &["rev-parse", "--verify", "HEAD"])
        .map_err(|_| "E900: worktree isolation needs a repository with a commit".to_string())?;
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let name = format!("{id}-{secs}");
    let path = Path::new(common.trim()).join("lvi/tasks").join(&name);
    let branch = format!("lvi/task-{name}");
    let path_text = path.to_string_lossy().into_owned();
    git(
        root,
        &["worktree", "add", "-q", "-b", &branch, &path_text, "HEAD"],
    )?;
    Ok(WorktreeInfo {
        root: root.to_path_buf(),
        path,
        branch,
        base: base.trim().to_string(),
    })
}

/// The files and the diff of the worktree against its base.
///
/// # Errors
///
/// Returns the message of git.
pub fn changes(wt: &WorktreeInfo) -> Result<(Vec<(char, String)>, String), String> {
    git(&wt.path, &["add", "-A"])?;
    let names = git(
        &wt.path,
        &["diff", "--cached", "--name-status", "--no-color", &wt.base],
    )?;
    let diff = git(&wt.path, &["diff", "--cached", "--no-color", &wt.base])?;
    Ok((parse_name_status(&names), diff))
}

/// `M\tsrc/a.rs` lines to `('M', "src/a.rs")`. A rename shows the new path.
fn parse_name_status(text: &str) -> Vec<(char, String)> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let status = parts.next()?.chars().next()?;
            Some((status, parts.next_back()?.to_string()))
        })
        .collect()
}

/// Apply the changes of the worktree to the main working tree. Without
/// `three_way`, the patch must fit as it is. With it, git merges, and may
/// leave conflict markers (and it stages the files).
///
/// # Errors
///
/// Returns `E907` for an empty patch, or the message of git.
pub fn apply(wt: &WorktreeInfo, three_way: bool) -> Result<(), String> {
    git(&wt.path, &["add", "-A"])?;
    let patch = git(
        &wt.path,
        &["diff", "--cached", "--binary", "--no-color", &wt.base],
    )?;
    if patch.is_empty() {
        return Err("E907: the task changed no file".into());
    }
    let mut args = vec!["apply", "--whitespace=nowarn"];
    if three_way {
        args.push("--3way");
    }
    args.push("-");
    let mut child = Command::new("git")
        .arg("-C")
        .arg(&wt.root)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(patch.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(format!(
        "E908: the patch does not apply: {}",
        why.lines().next().unwrap_or("git apply failed")
    ))
}

/// Delete the worktree and its branch.
///
/// # Errors
///
/// Returns the message of git.
pub fn remove(wt: &WorktreeInfo) -> Result<(), String> {
    let path = wt.path.to_string_lossy().into_owned();
    git(&wt.root, &["worktree", "remove", "--force", &path])?;
    git(&wt.root, &["branch", "-D", "-q", &wt.branch])?;
    Ok(())
}

/// Commit the changes to the branch of the worktree, and delete the
/// directory. The branch stays, so the user can read it later.
///
/// # Errors
///
/// Returns the message of git. The worktree stays then.
pub fn keep(wt: &WorktreeInfo, message: &str) -> Result<(), String> {
    git(&wt.path, &["add", "-A"])?;
    git(&wt.path, &["commit", "-q", "-m", message])?;
    let path = wt.path.to_string_lossy().into_owned();
    git(&wt.root, &["worktree", "remove", "--force", &path])?;
    Ok(())
}
