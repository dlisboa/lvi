//! The project root: the directory that the file picker, the grep
//! picker and the workspace symbol picker search, and the default root
//! of a language server.
//!
//! Each document has its own root (`Document::root`). `Editor` finds it
//! once, when it opens the file, and does not change it after: `:cd`
//! changes the working directory only. A document with no path uses the
//! root of the working directory. `Editor::project_root` gives the root
//! of the focused document.
//!
//! `project_root` walks up from the start file and stops at the first
//! directory that matches one of two rules:
//!
//! 1. The directory holds `.git`. A directory or a file matches, so a
//!    git worktree also matches.
//! 2. The parent of the directory has the name `.config`. Thus a file in
//!    `~/.config/nvim/lua/x.lua` gives `~/.config/nvim`.
//!
//! The nearest match wins. If no directory matches, the root is the
//! working directory at the time of the walk. The walk does not resolve
//! symlinks.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

/// The project root for `file`, or for `cwd` without a file. See the
/// module doc for the rules. A relative `file` starts from `cwd`.
pub fn project_root(file: Option<&Path>, cwd: &Path) -> PathBuf {
    let start = match file {
        Some(file) => {
            let file = absolute(file, cwd);
            if file.is_dir() {
                file
            } else {
                file.parent()
                    .map_or_else(|| cwd.to_path_buf(), Path::to_path_buf)
            }
        }
        None => cwd.to_path_buf(),
    };
    start
        .ancestors()
        .find(|dir| is_root(dir))
        .map_or_else(|| cwd.to_path_buf(), Path::to_path_buf)
}

/// The working directory of the process, or `/` if it is not known
/// (for example, if it was deleted).
pub fn working_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
}

/// True if `dir` holds `.git` or is a child of a `.config` directory.
fn is_root(dir: &Path) -> bool {
    let under_config = dir.parent().and_then(Path::file_name) == Some(OsStr::new(".config"));
    under_config || dir.join(".git").exists()
}

/// `path` joined to `cwd` if it is relative, with `.` and `..` removed
/// lexically. The file system is not read.
pub fn absolute(path: &Path, cwd: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in cwd.join(path).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A new, empty directory under the temp directory for one test.
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vibi-root-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x\n").unwrap();
    }

    #[test]
    fn a_git_directory_marks_the_root() {
        let t = temp("gitdir");
        fs::create_dir_all(t.join("proj/.git")).unwrap();
        let file = t.join("proj/a/b/f.rs");
        touch(&file);
        assert_eq!(project_root(Some(&file), &t), t.join("proj"));
    }

    #[test]
    fn a_git_file_marks_the_root() {
        let t = temp("gitfile");
        touch(&t.join("wt/.git"));
        let file = t.join("wt/src/f.rs");
        touch(&file);
        assert_eq!(project_root(Some(&file), &t), t.join("wt"));
    }

    #[test]
    fn a_child_of_config_is_the_root() {
        let t = temp("config");
        let file = t.join(".config/nvim/lua/x/init.lua");
        touch(&file);
        assert_eq!(project_root(Some(&file), &t), t.join(".config/nvim"));
    }

    #[test]
    fn the_nearest_match_wins() {
        let t = temp("nearest");
        fs::create_dir_all(t.join(".git")).unwrap();
        fs::create_dir_all(t.join(".config/app/plugin/.git")).unwrap();
        let file = t.join(".config/app/plugin/src/f.rs");
        touch(&file);
        assert_eq!(project_root(Some(&file), &t), t.join(".config/app/plugin"));
        let other = t.join(".config/app/other.lua");
        touch(&other);
        assert_eq!(project_root(Some(&other), &t), t.join(".config/app"));
    }

    #[test]
    fn no_match_gives_the_working_directory() {
        let t = temp("nomatch");
        let cwd = t.join("cwd");
        fs::create_dir_all(&cwd).unwrap();
        let file = t.join("elsewhere/f.txt");
        touch(&file);
        assert_eq!(project_root(Some(&file), &cwd), cwd);
        assert_eq!(project_root(None, &cwd), cwd);
    }

    #[test]
    fn without_a_file_the_walk_starts_at_the_working_directory() {
        let t = temp("nofile");
        fs::create_dir_all(t.join("proj/.git")).unwrap();
        let cwd = t.join("proj/src");
        fs::create_dir_all(&cwd).unwrap();
        assert_eq!(project_root(None, &cwd), t.join("proj"));
    }

    #[test]
    fn a_relative_file_starts_at_the_working_directory() {
        let t = temp("relative");
        fs::create_dir_all(t.join("proj/.git")).unwrap();
        let cwd = t.join("proj/src");
        touch(&cwd.join("f.rs"));
        assert_eq!(project_root(Some(Path::new("f.rs")), &cwd), t.join("proj"));
        let new_file = Path::new("../new/g.rs");
        assert_eq!(project_root(Some(new_file), &cwd), t.join("proj"));
    }

    #[test]
    fn dot_and_dot_dot_are_removed_without_the_file_system() {
        let cwd = Path::new("/a/b");
        assert_eq!(
            absolute(Path::new("../c/./d"), cwd),
            PathBuf::from("/a/c/d")
        );
        assert_eq!(absolute(Path::new("/x/y"), cwd), PathBuf::from("/x/y"));
    }
}
