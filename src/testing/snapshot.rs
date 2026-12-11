//! Snapshot tests: compare text with a file in `tests/snapshots/`.
//!
//! - If the file is missing, write it and fail: review the new file, then
//!   run the test again.
//! - If `UPDATE_SNAPSHOTS=1` is set, write the file and pass.
//! - Else compare, and fail with both texts if they differ.
//!
//! `assert_screen` also writes `target/shots/<name>.svg`, a picture of
//! the screen, so that you can look at it.

use std::path::{Path, PathBuf};

use super::svg::{SvgColors, surface_to_svg};
use crate::ui::cursor::CursorState;
use crate::ui::surface::Surface;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The snapshot file for `name`.
pub fn snapshot_path(name: &str) -> PathBuf {
    root().join("tests/snapshots").join(format!("{name}.txt"))
}

/// Compare `actual` with the snapshot `name`. See the module doc.
///
/// # Panics
///
/// Panics if the snapshot differs or is new.
#[track_caller]
pub fn assert_snapshot(name: &str, actual: &str) {
    let path = snapshot_path(name);
    let update = std::env::var_os("UPDATE_SNAPSHOTS").is_some_and(|v| v == "1");
    let expected = std::fs::read_to_string(&path).ok();
    if update || expected.is_none() {
        write_file(&path, actual);
        assert!(
            update,
            "new snapshot written to {}: review it and run the test again",
            path.display()
        );
        return;
    }
    let expected = expected.unwrap_or_default();
    assert!(
        expected == actual,
        "snapshot {name} differs\n--- expected ({})\n{expected}\n--- actual\n{actual}",
        path.display()
    );
}

/// Compare a rendered screen with the snapshot `name`, and write an SVG
/// picture of it to `target/shots/<name>.svg`.
///
/// # Panics
///
/// Panics if the snapshot differs or is new.
#[track_caller]
pub fn assert_screen(name: &str, surface: &Surface, cursor: CursorState) {
    let svg = surface_to_svg(surface, cursor.pos, SvgColors::default());
    write_file(
        &root().join("target/shots").join(format!("{name}.svg")),
        &svg,
    );
    assert_snapshot(name, &screen_text(surface, cursor));
}

/// The screen as text: a header with the cursor, then each row without
/// trailing spaces. Empty rows stay, so the layout is visible.
pub fn screen_text(surface: &Surface, cursor: CursorState) -> String {
    let mut out = format!("cursor: {:?} {:?}\n", cursor.pos, cursor.shape);
    let full = surface.to_text();
    let mut lines: Vec<&str> = full.split('\n').collect();
    lines.resize(usize::from(surface.area.h), "");
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn write_file(path: &Path, content: &str) {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("create the snapshot directory");
    }
    std::fs::write(path, content).expect("write the snapshot file");
}
