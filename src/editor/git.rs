//! Git metadata for the status line and the diff gutter.
//!
//! The branch name comes directly from `.git/HEAD`, without running `git`.
//! The diff gutter marks come from `git diff --unified=0 HEAD -- <file>`,
//! cached per save.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// How a line changed compared to `HEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    /// A newly added line.
    Added,
    /// A modified line.
    Changed,
    /// One or more lines were deleted after this line.
    Deleted,
}

/// Read the current branch name (or short commit hash) from `.git/HEAD`
/// above `path`. Runs no external command.
pub fn read_branch(path: &Path) -> Option<String> {
    let git_dir = find_git_dir(path)?;
    let head = fs::read_to_string(git_dir.join("HEAD")).ok()?;
    parse_head(&head)
}

/// Parse the contents of `.git/HEAD`.
pub fn parse_head(head: &str) -> Option<String> {
    let line = head.lines().next()?.trim();
    if let Some(branch) = line.strip_prefix("ref: refs/heads/") {
        return Some(branch.to_string());
    }
    if line.len() >= 7 && line.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(line[..7].to_string());
    }
    None
}

/// Locate the `.git` directory for `path` (following a `.git` file if needed).
fn find_git_dir(path: &Path) -> Option<PathBuf> {
    let start = if path.is_dir() { path } else { path.parent()? };
    for dir in start.ancestors() {
        let dot_git = dir.join(".git");
        if dot_git.is_dir() {
            return Some(dot_git);
        }
        if dot_git.is_file() {
            let text = fs::read_to_string(&dot_git).ok()?;
            let target = text.trim().strip_prefix("gitdir:")?.trim();
            let resolved = Path::new(target);
            return Some(if resolved.is_absolute() {
                resolved.to_path_buf()
            } else {
                dir.join(resolved)
            });
        }
    }
    None
}

/// Run `git diff --unified=0 HEAD -- <path>` and return changed 0-based lines.
pub fn diff_lines(path: &Path) -> BTreeMap<usize, DiffKind> {
    let Some(dir) = path.parent() else {
        return BTreeMap::new();
    };
    let Some(name) = path.file_name() else {
        return BTreeMap::new();
    };
    let Ok(out) = Command::new("git")
        .args(["diff", "--unified=0", "--no-color", "HEAD", "--"])
        .arg(name)
        .current_dir(dir)
        .output()
    else {
        return BTreeMap::new();
    };
    if !out.status.success() {
        return BTreeMap::new();
    }
    parse_unified_diff(&String::from_utf8_lossy(&out.stdout))
}

/// Parse hunk headers (`@@ -a[,b] +c[,d] @@`) from `git diff --unified=0`.
pub fn parse_unified_diff(diff: &str) -> BTreeMap<usize, DiffKind> {
    let mut marks = BTreeMap::new();
    for line in diff.lines() {
        let Some(rest) = line.strip_prefix("@@ -") else {
            continue;
        };
        let Some((ranges, _)) = rest.split_once(" @@") else {
            continue;
        };
        let Some((old_part, new_part)) = ranges.split_once(" +") else {
            continue;
        };
        let (_, old_count) = parse_range(old_part);
        let (new_start, new_count) = parse_range(new_part);
        if new_count == 0 {
            marks.insert(new_start.saturating_sub(1), DiffKind::Deleted);
        } else {
            let kind = if old_count == 0 {
                DiffKind::Added
            } else {
                DiffKind::Changed
            };
            let first = new_start.saturating_sub(1);
            for l in first..first + new_count {
                marks.insert(l, kind);
            }
        }
    }
    marks
}

/// Parse `start` or `start,count` from a unified diff hunk header.
fn parse_range(part: &str) -> (usize, usize) {
    match part.split_once(',') {
        Some((s, c)) => (s.parse().unwrap_or(0), c.parse().unwrap_or(0)),
        None => (part.parse().unwrap_or(0), 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_head_branch_and_detached() {
        assert_eq!(parse_head("ref: refs/heads/main\n"), Some("main".into()));
        assert_eq!(
            parse_head("0123456789abcdef0123456789abcdef01234567\n"),
            Some("0123456".into())
        );
        assert_eq!(parse_head("not a head"), None);
    }
}
