//! Pickers that load in the background: the 200-row limit, the job
//! that lists files on a worker thread, `<C-c>`, and the debounce of
//! live grep.

use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use vibi::app::file_list::{FileItem, FileLister, MAX_FILES, file_job, walk_paths};
use vibi::clock::Clock;
use vibi::config::Config;
use vibi::editor::Editor;
use vibi::input::key::{KeyCode, KeyEvent, Mods};
use vibi::job::{self, Job};
use vibi::testing::harness::Harness;
use vibi::ui::compositor::Component;
use vibi::ui::picker::{DEBOUNCE, MAX_ROWS, Open, Picker, PickerItem};

#[derive(Debug, Clone)]
struct Item(String);

impl PickerItem for Item {
    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.0)
    }

    fn on_accept(&self, ed: &mut Editor, _how: Open) {
        ed.set_info(format!("picked:{}", self.0));
    }
}

fn editor() -> Editor {
    Editor::with_text(Config::default(), "a\n")
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), Mods::CTRL)
}

/// Wait up to 5 s of real time for `done`.
fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < end, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A live search that counts its starts and finds nothing.
fn counting_search(count: &Arc<AtomicUsize>) -> impl FnMut(&str) -> Job<Item> + 'static {
    let count = Arc::clone(count);
    move |_query: &str| {
        count.fetch_add(1, Ordering::SeqCst);
        Job::finished(Vec::new())
    }
}

#[test]
fn only_the_best_200_matches_are_kept_and_drawn() {
    let items: Vec<Item> = (0..1000).map(|i| Item(format!("item_{i:04}"))).collect();
    let mut h = Harness::with_size("|a\n", 100, 300);
    h.app.layers.push(Box::new(Picker::new("items", items)));
    h.keys("");
    let screen = h.screen();
    assert!(screen.contains("1000/1000"), "the count shows all items");
    let rows = screen.lines().filter(|l| l.contains("item_")).count();
    assert_eq!(rows, MAX_ROWS, "{screen}");
    // <C-p> from the first row wraps to the last kept row.
    h.keys("<C-p><CR>");
    assert_eq!(h.message().as_deref(), Some("picked:item_0199"));
}

#[test]
fn the_filter_sees_every_item_not_only_the_kept_rows() {
    let items: Vec<Item> = (0..1000).map(|i| Item(format!("item_{i:04}"))).collect();
    let mut h = Harness::with_size("|a\n", 100, 24);
    h.app.layers.push(Box::new(Picker::new("items", items)));
    h.keys("item_0");
    assert!(h.screen().contains("1000/1000"), "{}", h.screen());
    h.keys("999<CR>");
    assert_eq!(h.message().as_deref(), Some("picked:item_0999"));
}

#[test]
fn two_quick_keys_start_one_search() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut picker = Picker::live("grep", "", counting_search(&count));
    let mut ed = editor();
    let clock = Clock::fake();
    let t0 = clock.now();
    picker.poll(t0);
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "no search for an empty query"
    );
    picker.handle_key(KeyEvent::char('a'), &mut ed);
    picker.poll(t0);
    picker.handle_key(KeyEvent::char('b'), &mut ed);
    picker.poll(t0 + Duration::from_millis(100));
    assert_eq!(
        picker.deadline(),
        Some(t0 + Duration::from_millis(100) + DEBOUNCE)
    );
    picker.poll(t0 + Duration::from_millis(200));
    assert_eq!(count.load(Ordering::SeqCst), 0, "still typing");
    picker.poll(t0 + Duration::from_millis(250));
    assert_eq!(count.load(Ordering::SeqCst), 1, "one search for `ab`");
    assert_eq!(picker.deadline(), None);
}

#[test]
fn the_query_of_grep_text_searches_at_once() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut picker = Picker::live("grep", "text", counting_search(&count));
    picker.poll(Clock::fake().now());
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn the_debounce_uses_the_fake_clock_of_the_app() {
    let count = Arc::new(AtomicUsize::new(0));
    let mut h = Harness::with_size("|a\n", 100, 24);
    h.app
        .layers
        .push(Box::new(Picker::live("grep", "", counting_search(&count))));
    h.keys_nowait("ab");
    assert_eq!(count.load(Ordering::SeqCst), 0);
    h.tick(100);
    assert_eq!(count.load(Ordering::SeqCst), 0);
    h.tick(50);
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

/// A live search whose job runs until it is cancelled. `stopped` becomes
/// true when the worker sees the cancel.
fn endless_search(
    count: &Arc<AtomicUsize>,
    stopped: &Arc<AtomicBool>,
) -> impl FnMut(&str) -> Job<Item> + 'static {
    let count = Arc::clone(count);
    let stopped = Arc::clone(stopped);
    move |query: &str| {
        count.fetch_add(1, Ordering::SeqCst);
        stopped.store(false, Ordering::SeqCst);
        let stopped = Arc::clone(&stopped);
        let query = query.to_string();
        job::spawn(None, MAX_ROWS, move |sink| {
            sink.add(Item(format!("hit for {query}")));
            sink.flush();
            while !sink.is_cancelled() {
                std::thread::sleep(Duration::from_millis(1));
            }
            stopped.store(true, Ordering::SeqCst);
        })
    }
}

#[test]
fn ctrl_c_stops_the_search_and_a_new_key_starts_it_again() {
    let count = Arc::new(AtomicUsize::new(0));
    let stopped = Arc::new(AtomicBool::new(false));
    let mut picker = Picker::live("grep", "foo", endless_search(&count, &stopped));
    let mut ed = editor();
    let clock = Clock::fake();
    let t0 = clock.now();
    picker.poll(t0);
    assert!(picker.is_loading());
    wait_for("the first hit", || {
        picker.poll(t0);
        picker.query() == "foo" && picker.item_count() == 1
    });
    picker.handle_key(ctrl('c'), &mut ed);
    assert!(!picker.is_loading());
    wait_for("the worker sees the cancel", || {
        stopped.load(Ordering::SeqCst)
    });
    picker.poll(t0 + Duration::from_secs(1));
    assert_eq!(count.load(Ordering::SeqCst), 1, "no restart without a key");
    assert_eq!(picker.item_count(), 1, "the results stay");
    picker.handle_key(KeyEvent::char('x'), &mut ed);
    picker.poll(t0 + Duration::from_secs(2));
    picker.poll(t0 + Duration::from_secs(2) + DEBOUNCE);
    assert_eq!(
        count.load(Ordering::SeqCst),
        2,
        "a new query searches again"
    );
    assert!(picker.is_loading());
}

#[test]
fn ctrl_c_on_the_file_list_keeps_the_files_and_typing_only_filters() {
    let dir = temp("ctrl-c-files");
    let (gate_tx, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let lister = FileLister::new(move |_root: &Path, sink: &job::Sink<FileItem>| {
        for i in 0..10 {
            sink.add(FileItem::new(
                Path::new("/r"),
                Path::new(&format!("f{i}.txt")),
            ));
        }
        sink.flush();
        let _ = gate.lock().map(|g| g.recv_timeout(Duration::from_secs(5)));
        for i in 10..20 {
            sink.add(FileItem::new(
                Path::new("/r"),
                Path::new(&format!("f{i}.txt")),
            ));
        }
    });
    let mut picker = Picker::with_job("files", file_job(&lister, &dir, None));
    let mut ed = editor();
    let now = Clock::fake().now();
    wait_for("ten files", || {
        picker.poll(now);
        picker.item_count() == 10
    });
    picker.handle_key(ctrl('c'), &mut ed);
    assert!(!picker.is_loading());
    let _ = gate_tx.send(());
    picker.handle_key(KeyEvent::char('1'), &mut ed);
    picker.poll(now + Duration::from_secs(1));
    std::thread::sleep(Duration::from_millis(20));
    picker.poll(now + Duration::from_secs(2));
    assert_eq!(picker.item_count(), 10, "no new listing");
    assert!(!picker.is_loading());
}

/// A new, empty directory under the temp directory for one test.
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vibi-picker-async-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn the_file_picker_takes_keys_while_the_list_loads() {
    let dir = temp("loading");
    for i in 0..300 {
        fs::write(dir.join(format!("file_{i:03}.txt")), "x\n").expect("write");
    }
    let (gate_tx, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let tree = dir.clone();
    let mut h = Harness::with_size("|a\n", 100, 300);
    h.app.file_lister = FileLister::new(move |_root: &Path, sink: &job::Sink<FileItem>| {
        let mut names: Vec<PathBuf> = fs::read_dir(&tree)
            .expect("read dir")
            .flatten()
            .map(|e| PathBuf::from(e.file_name()))
            .collect();
        names.sort();
        for (i, name) in names.iter().enumerate() {
            if i == 250 {
                sink.flush();
                let _ = gate.lock().map(|g| g.recv_timeout(Duration::from_secs(5)));
            }
            sink.add(FileItem::new(&tree, name));
        }
    });
    h.keys_nowait("<Space>f");
    assert!(h.app.layers.has("picker"), "the picker opens at once");
    let end = Instant::now() + Duration::from_secs(5);
    while !h.screen().contains("250/250+") {
        assert!(Instant::now() < end, "{}", h.screen());
        std::thread::sleep(Duration::from_millis(2));
        h.keys_nowait("");
    }
    let rows = h.screen().lines().filter(|l| l.contains("file_")).count();
    assert_eq!(rows, MAX_ROWS, "at most 200 rows");
    h.keys_nowait("file_24");
    assert!(h.screen().contains("16/250+"), "{}", h.screen());
    assert!(h.screen().contains("file_249.txt"), "{}", h.screen());
    let _ = gate_tx.send(());
    h.keys("");
    assert!(h.screen().contains("21/300 "), "{}", h.screen());
    assert!(!h.screen().contains("300+"), "{}", h.screen());
    h.keys("9<CR>");
    assert_eq!(h.app.editor.current().1.display_name(), "file_249.txt");
}

#[test]
fn closing_the_picker_kills_the_child_process() {
    let pid = Arc::new(AtomicU32::new(0));
    let seen = Arc::clone(&pid);
    let search = move |_query: &str| {
        let seen = Arc::clone(&seen);
        job::spawn(None, MAX_ROWS, move |sink: &job::Sink<Item>| {
            let mut cmd = Command::new("sh");
            cmd.args(["-c", "echo $$; exec sleep 30"]);
            let _ = sink.lines(&mut cmd, |line| {
                seen.store(line.trim().parse().unwrap_or(0), Ordering::SeqCst);
                true
            });
        })
    };
    let mut h = Harness::with_size("|a\n", 100, 24);
    h.app
        .layers
        .push(Box::new(Picker::live("grep", "q", search)));
    h.keys_nowait("<C-n>");
    wait_for("the child prints its pid", || {
        pid.load(Ordering::SeqCst) != 0
    });
    let pid = pid.load(Ordering::SeqCst).to_string();
    assert!(alive(&pid), "the child runs");
    h.keys_nowait("<Esc>");
    assert!(!h.app.layers.has("picker"));
    wait_for("the child exits", || !alive(&pid));
}

/// True if the process `pid` exists, a zombie included.
fn alive(pid: &str) -> bool {
    let out = Command::new("ps")
        .args(["-p", pid, "-o", "stat="])
        .output()
        .expect("run ps");
    !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

#[test]
fn the_file_job_stops_at_max_files() {
    let calls = Arc::new(AtomicUsize::new(0));
    let added = Arc::clone(&calls);
    let lister = FileLister::new(move |_root: &Path, sink: &job::Sink<FileItem>| {
        let mut i = 0usize;
        while sink.add(FileItem::new(Path::new("/r"), Path::new(&format!("{i}")))) {
            i += 1;
        }
        added.store(i + 1, Ordering::SeqCst);
    });
    let job = file_job(&lister, Path::new("/r"), None);
    let mut items = Vec::new();
    wait_for("the job ends", || {
        let done = job.is_done();
        items.extend(job.take());
        done
    });
    assert_eq!(items.len(), MAX_FILES);
    assert_eq!(calls.load(Ordering::SeqCst), MAX_FILES, "the lister stops");
}

#[test]
fn the_walk_skips_hidden_and_heavy_directories() {
    let dir = temp("walk");
    for rel in [
        "keep.txt",
        ".hidden_file",
        "src/main.rs",
        ".git/config",
        ".cache/x",
        "node_modules/m/index.js",
        "target/debug/vibi",
        "Library/Caches/c",
        ".Trash/old",
        "a/node_modules/n",
    ] {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, "x").expect("write");
    }
    let mut seen = Vec::new();
    walk_paths(&dir, &mut |rel| {
        seen.push(rel.display().to_string());
        true
    });
    seen.sort();
    assert_eq!(seen, [".hidden_file", "keep.txt", "src/main.rs"]);
}

#[test]
fn dropping_a_job_kills_and_reaps_its_child() {
    let pid = Arc::new(AtomicU32::new(0));
    let seen = Arc::clone(&pid);
    let job: Job<Item> = job::spawn(None, 10, move |sink| {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "echo $$; exec sleep 30"]);
        let _ = sink.lines(&mut cmd, |line| {
            seen.store(line.trim().parse().unwrap_or(0), Ordering::SeqCst);
            true
        });
    });
    wait_for("the pid", || pid.load(Ordering::SeqCst) != 0);
    assert_eq!(job.pid(), Some(pid.load(Ordering::SeqCst)));
    let pid = pid.load(Ordering::SeqCst).to_string();
    drop(job);
    assert!(!alive(&pid), "killed and reaped at once");
}
