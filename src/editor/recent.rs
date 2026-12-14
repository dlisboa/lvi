//! Recent files list stored at `~/Library/Application Support/vibi/recent`.
//!
//! Keeps up to `MAX_RECENT` unique paths, most recently opened first. Errors
//! reading or writing the file are ignored so read-only environments work.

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

/// Record `opened` at the front of the recent-files list.
pub fn record(opened: &Path) {
    let Some(store) = store_path() else {
        return;
    };
    let abs = std::path::absolute(opened).unwrap_or_else(|_| opened.to_path_buf());
    let mut list = load();
    list.retain(|p| p != &abs);
    list.insert(0, abs);
    list.truncate(MAX_RECENT);
    if let Some(parent) = store.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut body = String::new();
    for p in &list {
        let _ = writeln!(body, "{}", p.display());
    }
    let _ = fs::write(store, body);
}
