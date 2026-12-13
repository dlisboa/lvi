//! Files that an agent changes on disk: clean buffers reload, buffers with
//! unsaved edits keep their text.

use std::fs::{self, File};
use std::path::PathBuf;
use std::time::Duration;

use lvi::editor::tasks::{TaskId, TaskStatus};
use lvi::event::Event;
use lvi::testing::fake_agent::FakeAgent;
use lvi::testing::harness::Harness;

/// A new file in `target/test-tmp/<name>/`, with `text`.
fn file(name: &str, text: &str) -> PathBuf {
    let dir = PathBuf::from("target/test-tmp").join(name);
    fs::create_dir_all(&dir).expect("a test directory");
    let path = dir.join("a.txt");
    fs::write(&path, text).expect("write the file");
    path
}

/// Write `text` and make the file newer than any earlier read.
fn agent_writes(path: &PathBuf, text: &str) {
    fs::write(path, text).expect("write the file");
    let later = fs::metadata(path)
        .and_then(|m| m.modified())
        .expect("mtime")
        + Duration::from_secs(2);
    File::options()
        .write(true)
        .open(path)
        .expect("open")
        .set_modified(later)
        .expect("set mtime");
}

fn setup(name: &str, text: &str) -> (Harness, FakeAgent, PathBuf) {
    let path = file(name, text);
    let fake = FakeAgent::new();
    let mut h = Harness::with_agents("|", fake.spawner());
    h.keys(&format!(":e {}<CR>", path.display()));
    (h, fake, path)
}

fn text(h: &Harness) -> String {
    h.app.editor.current().1.text.to_string()
}

#[test]
fn a_clean_buffer_reloads_when_the_task_ends() {
    let (mut h, fake, path) = setup("disk-clean", "old\n");
    h.keys(":ai change it<CR>");
    agent_writes(&path, "new text\n");
    assert_eq!(text(&h), "old\n", "a running task changes no buffer");
    fake.finish(0, None);
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.status == TaskStatus::Done)
    });
    assert_eq!(text(&h), "new text\n");
    let message = h.message().expect("a message");
    assert!(
        message.starts_with("task 1 done: change it (:tasks); reloaded a.txt (task 1)"),
        "{message}"
    );
}

#[test]
fn a_buffer_with_edits_keeps_its_text_and_warns_once() {
    let (mut h, fake, path) = setup("disk-dirty", "old\n");
    h.keys("ione <Esc>:ai change it<CR>");
    agent_writes(&path, "agent text\n");
    fake.finish(0, None);
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.status == TaskStatus::Done)
    });
    assert_eq!(text(&h), "one old\n");
    let message = h.message().expect("a message");
    assert!(
        message.contains("a.txt changed on disk (task 1)") && message.contains(":e!"),
        "{message}"
    );
    h.app.editor.message = None;
    h.app.handle_event(Event::Focus(true));
    assert_eq!(h.message(), None, "one warning for one change");
    h.keys(":e!<CR>");
    assert_eq!(text(&h), "agent text\n");
}

#[test]
fn the_focus_event_reloads_while_a_task_runs() {
    let (mut h, _fake, path) = setup("disk-focus", "old\n");
    h.keys(":ai change it<CR>");
    agent_writes(&path, "from the agent\n");
    h.app.handle_event(Event::Focus(true));
    assert_eq!(text(&h), "from the agent\n");
    assert_eq!(h.message().as_deref(), Some("reloaded a.txt (on focus)"));
}

#[test]
fn nothing_changed_nothing_happens() {
    let (mut h, fake, _path) = setup("disk-same", "same\n");
    h.keys(":ai look<CR>");
    fake.finish(0, None);
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.status == TaskStatus::Done)
    });
    assert_eq!(text(&h), "same\n");
    assert_eq!(h.message().as_deref(), Some("task 1 done: look (:tasks)"));
}

#[test]
fn without_tasks_the_focus_event_does_not_reload() {
    let (mut h, _fake, path) = setup("disk-notasks", "old\n");
    agent_writes(&path, "other program\n");
    h.app.handle_event(Event::Focus(true));
    assert_eq!(text(&h), "old\n");
}

#[test]
fn a_cancelled_task_still_reloads_what_it_wrote() {
    let (mut h, fake, path) = setup("disk-cancel", "old\n");
    h.keys(":ai change it<CR>");
    agent_writes(&path, "half done\n");
    h.keys(":task-cancel<CR>");
    h.wait_until(|h| text(h) == "half done\n");
    assert!(fake.was_cancelled(0));
}
