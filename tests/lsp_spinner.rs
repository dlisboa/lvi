//! The LSP spinner in the status line: it shows that a server is busy,
//! not what it does. The messages of a server change too fast to read.

use std::fs;

use vibi::lsp::json::Json;
use vibi::obj;
use vibi::testing::fake_lsp::FakeLsp;
use vibi::testing::harness::Harness;
use vibi::ui::statusline::{SPINNER, SPINNER_MS};

fn start(name: &str, fake: &FakeLsp) -> Harness {
    // Under the temp directory with its own `.git`, so the project root
    // is not the repository of vibi.
    let base = fs::canonicalize(std::env::temp_dir()).expect("the temp directory");
    let dir = base.join(format!("vibi-lsp-spinner-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("create the project");
    fs::create_dir_all(dir.join(".git")).expect("create .git");
    fs::write(dir.join("Cargo.toml"), "[package]\n").expect("write Cargo.toml");
    fs::write(dir.join("src/main.rs"), "fn main() {}\n").expect("write main.rs");
    let mut h = Harness::with_lsp(fake.spawner());
    h.keys(&format!(":e {}<CR>", dir.join("src/main.rs").display()));
    h.wait_until(|_| fake.count("textDocument/didOpen") == 1);
    h
}

fn progress(fake: &FakeLsp, token: Json, value: Json) {
    fake.send(&obj! {
        "jsonrpc" => "2.0",
        "method" => "$/progress",
        "params" => obj! { "token" => token, "value" => value },
    });
}

fn begin(fake: &FakeLsp, token: &str) {
    let value = obj! { "kind" => "begin", "title" => "Indexing", "message" => "0/10 crates", "percentage" => 0 };
    progress(fake, token.into(), value);
}

fn end(fake: &FakeLsp, token: &str) {
    progress(fake, token.into(), obj! { "kind" => "end" });
}

fn spinner_on_screen(h: &Harness) -> Option<char> {
    h.screen().chars().find(|c| SPINNER.contains(c))
}

fn busy(h: &Harness) -> bool {
    h.app.editor.lsp_activity.is_busy()
}

#[test]
fn work_shows_a_spinner_and_no_text_and_ends() {
    let fake = FakeLsp::new();
    let mut h = start("spin-basic", &fake);
    assert_eq!(
        spinner_on_screen(&h),
        None,
        "an idle server shows no spinner"
    );
    begin(&fake, "rustAnalyzer/Indexing");
    h.wait_until(busy);
    assert!(spinner_on_screen(&h).is_some(), "{}", h.screen());
    for message in ["12/90 crates", "serde", "core"] {
        let value = obj! { "kind" => "report", "message" => message, "percentage" => 42 };
        progress(&fake, "rustAnalyzer/Indexing".into(), value);
    }
    h.pump();
    h.wait_until(|h| h.app.editor.lsp_activity.is_busy());
    let screen = h.screen();
    for text in ["Indexing", "crates", "serde", "42%", "core"] {
        assert!(
            !screen.contains(text),
            "the status line shows no text of the server: {text}\n{screen}"
        );
    }
    end(&fake, "rustAnalyzer/Indexing");
    h.wait_until(|h| !busy(h));
    assert_eq!(spinner_on_screen(&h), None, "the spinner goes away");
    assert!(h.screen().contains("LSP"), "the idle marker stays");
}

#[test]
fn the_spinner_stays_until_all_work_ends() {
    let fake = FakeLsp::new();
    let mut h = start("spin-two", &fake);
    begin(&fake, "a");
    begin(&fake, "b");
    begin(&fake, "a");
    h.wait_until(|h| h.app.editor.lsp_activity.tokens.len() == 2);
    end(&fake, "a");
    h.wait_until(|h| h.app.editor.lsp_activity.tokens.len() == 1);
    assert!(spinner_on_screen(&h).is_some());
    end(&fake, "b");
    h.wait_until(|h| !busy(h));
    assert_eq!(spinner_on_screen(&h), None);
}

#[test]
fn a_numeric_token_works_too() {
    let fake = FakeLsp::new();
    let mut h = start("spin-int", &fake);
    progress(
        &fake,
        Json::Int(7),
        obj! { "kind" => "begin", "title" => "x" },
    );
    h.wait_until(busy);
    progress(&fake, Json::Int(7), obj! { "kind" => "end" });
    h.wait_until(|h| !busy(h));
}

#[test]
fn the_spinner_turns_with_time() {
    let fake = FakeLsp::new();
    let mut h = start("spin-time", &fake);
    begin(&fake, "t");
    h.wait_until(busy);
    let mut seen = Vec::new();
    for _ in 0..SPINNER.len() {
        h.tick(SPINNER_MS);
        seen.push(spinner_on_screen(&h).expect("a spinner frame"));
    }
    let mut all = seen.clone();
    all.sort_unstable();
    all.dedup();
    assert_eq!(
        all.len(),
        SPINNER.len(),
        "a new frame for each step: {seen:?}"
    );
    h.tick(SPINNER_MS / 4);
    assert_eq!(
        spinner_on_screen(&h),
        seen.last().copied(),
        "no step before the time"
    );
}

#[test]
fn a_server_that_dies_takes_its_work_with_it() {
    let fake = FakeLsp::new();
    let mut h = start("spin-crash", &fake);
    begin(&fake, "t");
    h.wait_until(busy);
    fake.crash();
    h.wait_until(|h| !busy(h));
    assert_eq!(spinner_on_screen(&h), None);
}

#[test]
fn a_starting_server_shows_the_spinner() {
    let mut h = Harness::new("hello\n");
    h.app.editor.lsp_activity.starting = true;
    h.pump();
    assert!(spinner_on_screen(&h).is_some(), "{}", h.screen());
    h.app.editor.lsp_activity.starting = false;
    h.pump();
    assert_eq!(spinner_on_screen(&h), None);
}
