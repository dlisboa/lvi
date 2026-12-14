//! The sign column of the gutter stays when a language server is
//! configured, so the text does not move when the first diagnostic comes.

use std::fs;
use std::path::PathBuf;

use vibi::editor::lsp_state::{Diagnostic, Severity};
use vibi::editor::view::View;
use vibi::testing::harness::Harness;

/// A harness that shows the file `name` with a few lines.
fn open(dir: &str, name: &str) -> Harness {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-tmp/sign-column")
        .join(dir);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create dir");
    let path = dir.join(name);
    fs::write(&path, "one\ntwo\nthree\n").expect("write");
    let mut h = Harness::with_size("|\n", 40, 8);
    h.keys(&format!(":e {}<CR>", path.display()));
    h.app.render().expect("render");
    h
}

fn gutter(h: &Harness) -> u16 {
    let (_, doc) = h.app.editor.current();
    View::gutter_width_for(doc, &h.app.editor.config.options)
}

fn diagnostic() -> Diagnostic {
    Diagnostic {
        range: (0, 3),
        severity: Severity::Error,
        message: "boom".into(),
        source: None,
        code: None,
    }
}

#[test]
fn a_language_with_a_server_keeps_the_sign_column() {
    let mut h = open("rs", "main.rs");
    let before = gutter(&h);
    h.app.editor.current_mut().1.diagnostics.push(diagnostic());
    h.app.render().expect("render");
    assert_eq!(
        gutter(&h),
        before,
        "the first diagnostic does not move the text"
    );
}

#[test]
fn a_language_without_a_server_has_no_sign_column() {
    let mut rs = open("rs-cmp", "main.rs");
    let mut txt = open("txt", "notes.txt");
    assert_eq!(gutter(&rs), gutter(&txt) + 1, "one column for the signs");
    // The column appears with a diagnostic, as before.
    txt.app
        .editor
        .current_mut()
        .1
        .diagnostics
        .push(diagnostic());
    txt.app.render().expect("render");
    assert_eq!(gutter(&txt), gutter(&rs));
    rs.app.render().expect("render");
}
