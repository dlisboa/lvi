//! The LSP features against the real rust-analyzer. Ignored by default:
//! run with `cargo test --test lsp_real -- --ignored` when rust-analyzer
//! is installed (`rustup component add rust-analyzer`).

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use lvi::lsp::client::process_spawner;
use lvi::testing::harness::Harness;

/// A copy of `tests/fixtures/lsp-demo` in `target/test-tmp/<name>`.
fn demo(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("target/test-tmp").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("create");
    for file in ["Cargo.toml", "src/main.rs"] {
        fs::copy(
            root.join("tests/fixtures/lsp-demo").join(file),
            dir.join(file),
        )
        .expect("copy");
    }
    dir
}

fn open(name: &str) -> Harness {
    let dir = demo(name);
    let mut h = Harness::with_lsp(process_spawner());
    h.keys(&format!(":e {}<CR>", dir.join("src/main.rs").display()));
    h.wait_until(|h| {
        h.app
            .editor
            .current()
            .1
            .lsp
            .as_ref()
            .is_some_and(|l| l.version > 0)
    });
    h
}

/// Repeat `keys` until `done`, for a server that is still indexing.
fn retry(h: &mut Harness, keys: &str, done: impl Fn(&Harness) -> bool) {
    for _ in 0..30 {
        h.keys(keys);
        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        while std::time::Instant::now() < deadline && !done(h) {
            h.wait_until(|_| true);
            std::thread::sleep(Duration::from_millis(50));
            h.pump();
        }
        if done(h) {
            return;
        }
    }
    panic!("no result for {keys:?}: {:?}", h.message());
}

#[test]
#[ignore = "needs rust-analyzer"]
fn real_goto_rename_complete() {
    let mut h = open("lsp_real");
    h.keys("7Gfd");
    retry(&mut h, "gd", |h| {
        h.app.editor.current().0.cursors.primary().pos == 24
    });
    h.keys("<C-o>");
    retry(&mut h, "<Space>r<C-u>sum<CR>", |h| {
        h.text().contains("fn sum") && h.text().contains("= sum(")
    });
    h.keys("9GOlet z = su");
    retry(&mut h, "", |h| h.app.layers.has("menu"));
    h.keys("<CR><Esc>");
    assert!(h.text().contains("let z = sum"), "{}", h.text());
}
