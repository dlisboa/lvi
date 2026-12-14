//! Recent files list stored at `~/Library/Application Support/vibi/recent`.
//!
//! Keeps up to `MAX_RECENT` unique absolute paths, most recently opened
//! first. Errors reading or writing the file are ignored so read-only
//! environments work. The editor keeps a copy in `Editor::recent_files`
//! for the start screen and the recent-files picker (`<Space>o`).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The maximum number of recent files kept.
const MAX_RECENT: usize = 20;

/// The path to the recent-files list on macOS.
fn store_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Application Support/vibi/recent"))
}

/// Load the saved recent files (at most `MAX_RECENT`).
pub fn load() -> Vec<PathBuf> {
    let Some(path) = store_path() else {
        return Vec::new();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .take(MAX_RECENT)
        .map(PathBuf::from)
        .collect()
}

/// Put the absolute form of `opened` at the front of `list`. Remove the
/// older entry for the same path and keep at most `MAX_RECENT` entries.
pub fn push_front(list: &mut Vec<PathBuf>, opened: &Path) {
    let abs = std::path::absolute(opened).unwrap_or_else(|_| opened.to_path_buf());
    list.retain(|p| p != &abs);
    list.insert(0, abs);
    list.truncate(MAX_RECENT);
}

/// Record `opened` at the front of the saved recent-files list.
pub fn record(opened: &Path) {
    let Some(store) = store_path() else {
        return;
    };
    let mut list = load();
    push_front(&mut list, opened);
    if let Some(parent) = store.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut body = String::new();
    for p in &list {
        let _ = writeln!(body, "{}", p.display());
    }
    let _ = fs::write(store, body);
}

#[cfg(test)]
mod tests {
    use super::{MAX_RECENT, push_front};
    use std::path::PathBuf;

    #[test]
    fn push_front_moves_a_known_path_to_the_front() {
        let mut list = vec![PathBuf::from("/a"), PathBuf::from("/b")];
        push_front(&mut list, &PathBuf::from("/b"));
        assert_eq!(list, vec![PathBuf::from("/b"), PathBuf::from("/a")]);
    }

    #[test]
    fn push_front_makes_the_path_absolute_and_keeps_the_limit() {
        let mut list: Vec<PathBuf> = (0..MAX_RECENT)
            .map(|i| PathBuf::from(format!("/f{i}")))
            .collect();
        push_front(&mut list, &PathBuf::from("rel.txt"));
        assert_eq!(list.len(), MAX_RECENT);
        assert!(list[0].is_absolute() && list[0].ends_with("rel.txt"));
        assert!(!list.contains(&PathBuf::from(format!("/f{}", MAX_RECENT - 1))));
    }
}
