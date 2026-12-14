//! The root of a language server is the project root of the document,
//! except in a monorepo: if no root marker of the server spec is in the
//! project root, the nearest marker above the file wins.
//!
//! Each tree is under the temp directory and has its own `.git`, so the
//! `.git` and `Cargo.toml` of vibi itself are not found.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use vibi::lsp::client::Spawner;
use vibi::lsp::json::Json;
use vibi::lsp::registry::server_root;
use vibi::testing::fake_lsp::FakeLsp;
use vibi::testing::harness::Harness;

/// A new, empty directory under the temp directory for one test.
fn temp(name: &str) -> PathBuf {
    let base = fs::canonicalize(std::env::temp_dir()).expect("the temp directory");
    let dir = base.join(format!("vibi-lsp-root-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".git")).expect("create .git");
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("create dir");
    fs::write(path, text).expect("write file");
}

/// A spawner that records the root of each start, then starts `fake`.
fn recording(fake: &FakeLsp, seen: &Arc<Mutex<Vec<PathBuf>>>) -> Spawner {
    let inner = fake.spawner();
    let seen = Arc::clone(seen);
    Arc::new(move |spec, root: &Path| {
        seen.lock().expect("lock").push(root.to_path_buf());
        inner(spec, root)
    })
}

/// Open each file in turn and wait for its `didOpen`.
fn open_all(fake: &FakeLsp, seen: &Arc<Mutex<Vec<PathBuf>>>, files: &[PathBuf]) {
    let mut h = Harness::with_lsp(recording(fake, seen));
    for (i, file) in files.iter().enumerate() {
        h.keys(&format!(":e {}<CR>", file.display()));
        // The event that attaches a document does not open it.
        h.keys("<Esc>");
        h.wait_until(|_| fake.count("textDocument/didOpen") == i + 1);
    }
}

fn root_uri(fake: &FakeLsp) -> Option<String> {
    let init = &fake.messages("initialize")[0];
    let uri = init.path(&["params", "rootUri"]).and_then(Json::as_str);
    uri.map(str::to_string)
}

#[test]
fn files_of_one_project_share_one_server_at_the_project_root() {
    let ws = temp("workspace");
    write(&ws.join("Cargo.toml"), "[workspace]\n");
    for name in ["a", "b"] {
        write(&ws.join(format!("crates/{name}/Cargo.toml")), "[package]\n");
        write(&ws.join(format!("crates/{name}/src/lib.rs")), "fn f() {}\n");
    }
    let fake = FakeLsp::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let files = [
        ws.join("crates/a/src/lib.rs"),
        ws.join("crates/b/src/lib.rs"),
    ];
    open_all(&fake, &seen, &files);
    assert_eq!(*seen.lock().expect("lock"), [ws.as_path()]);
    assert_eq!(root_uri(&fake), Some(format!("file://{}", ws.display())));
}

#[test]
fn a_monorepo_sub_project_gets_its_own_server_root() {
    let mono = temp("monorepo");
    write(&mono.join("README.md"), "# mono\n");
    write(&mono.join("tool/Cargo.toml"), "[package]\n");
    write(&mono.join("tool/src/main.rs"), "fn main() {}\n");
    let fake = FakeLsp::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    open_all(&fake, &seen, &[mono.join("tool/src/main.rs")]);
    assert_eq!(*seen.lock().expect("lock"), [mono.join("tool")]);
    assert_eq!(
        root_uri(&fake),
        Some(format!("file://{}", mono.join("tool").display()))
    );
}

#[test]
fn server_root_rules() {
    let t = temp("rules");
    write(&t.join("Gemfile"), "\n");
    write(&t.join("sub/Gemfile"), "\n");
    let markers = ["Gemfile", ".git"];
    let file = t.join("sub/a.rb");
    assert_eq!(server_root(&markers, &file, &t), t, "a marker in the root");
    let only_git = [".git"];
    assert_eq!(server_root(&only_git, &file, &t), t, "only .git");
    let cargo = ["Cargo.toml", ".git"];
    assert_eq!(server_root(&cargo, &file, &t), t, "nearest .git");
    let outside = Path::new("/nowhere/x.rb");
    assert_eq!(
        server_root(&markers, outside, &t),
        Path::new("/nowhere"),
        "a file outside the root"
    );
}
