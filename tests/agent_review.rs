//! Review of worktree tasks: `:task-diff`, `:task-apply` and `:task-discard`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use lvi::config::agents::Isolation;
use lvi::editor::tasks::{Changes, Review, TaskId};
use lvi::testing::fake_agent::FakeAgent;
use lvi::testing::harness::Harness;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A repository with `a.txt` = "one\ntwo\nthree\n", open in the editor.
fn setup(name: &str) -> (Harness, FakeAgent, PathBuf) {
    let root = std::env::temp_dir().join("lvi-tests").join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("a test directory");
    git(&root, &["init", "-q"]);
    fs::write(root.join("a.txt"), "one\ntwo\nthree\n").expect("write");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let fake = FakeAgent::new();
    let mut h = Harness::with_agents("|", fake.spawner());
    h.app.editor.config.agents.agents[0].isolation = Isolation::Worktree;
    h.keys(&format!(":e {}<CR>", root.join("a.txt").display()));
    (h, fake, root)
}

/// Run a task that changes `a.txt` and adds `new.txt`, and wait for its
/// changes.
fn run_task(h: &mut Harness, fake: &FakeAgent, n: usize) {
    h.keys(":ai change things<CR>");
    h.wait_until(|_| fake.launches().len() > n);
    let cwd = fake.launches()[n].cwd.clone();
    fs::write(cwd.join("a.txt"), "one\nTWO\nthree\n").expect("agent edit");
    fs::write(cwd.join("new.txt"), "agent\n").expect("agent file");
    fake.finish(n, None);
    h.wait_until(|h| {
        let id = u32::try_from(n + 1).expect("small");
        h.app
            .editor
            .tasks
            .get(TaskId(id))
            .is_some_and(|t| matches!(t.changes, Some(Changes::Ready { .. })))
    });
}

fn message(h: &Harness) -> String {
    h.message().expect("a message")
}

/// Wait until `path` is gone: a thread removes the worktree.
fn gone(path: &Path) -> bool {
    let start = Instant::now();
    while path.exists() {
        if start.elapsed() > Duration::from_secs(5) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[test]
fn the_diff_window_shows_and_colors_the_diff() {
    let (mut h, fake, _root) = setup("rv-diff");
    run_task(&mut h, &fake, 0);
    h.keys(":task-diff<CR>");
    let screen = h.screen();
    assert!(screen.contains("[task 1 diff]"), "{screen}");
    assert!(
        screen.contains("+TWO") && screen.contains("-two"),
        "{screen}"
    );
    let theme = h.app.editor.config.theme.clone();
    let frame = &h.app.backend().screen;
    let cell = |needle: &str| {
        let (y, line) = screen
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(needle))
            .expect("line");
        frame
            .get(
                u16::try_from(line.find(needle).expect("x")).expect("x"),
                u16::try_from(y).expect("y"),
            )
            .expect("cell")
            .style
    };
    assert_eq!(cell("+TWO").fg, theme.diff_add.fg);
    assert_eq!(cell("-two").fg, theme.diff_delete.fg);
    assert_eq!(cell("@@").fg, theme.diff_change.fg);
    assert!(theme.diff_add.fg.is_some());
}

#[test]
fn apply_writes_the_working_tree_and_reloads_buffers() {
    let (mut h, fake, root) = setup("rv-apply");
    run_task(&mut h, &fake, 0);
    let worktree = fake.launches()[0].cwd.clone();
    h.keys(":task-apply<CR>");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        "one\nTWO\nthree\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("new.txt")).expect("read"),
        "agent\n"
    );
    assert!(
        message(&h).starts_with("task 1 applied: 2 files; reloaded a.txt (task 1)"),
        "{}",
        message(&h)
    );
    assert_eq!(
        h.app.editor.current().1.text.to_string(),
        "one\nTWO\nthree\n"
    );
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").review,
        Review::Applied
    );
    assert!(gone(&worktree), "the worktree is removed");
    h.keys(":task-apply<CR>");
    assert!(message(&h).starts_with("E911"), "{}", message(&h));
    h.keys(":task-apply 1<CR>");
    assert_eq!(message(&h), "E913: task 1 is already applied");
}

#[test]
fn a_diverged_tree_needs_the_bang() {
    let (mut h, fake, root) = setup("rv-bang");
    let lines = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n";
    fs::write(root.join("a.txt"), lines).expect("eight lines");
    git(&root, &["commit", "-q", "-am", "eight lines"]);
    h.keys(":e!<CR>:ai change l6<CR>");
    h.wait_until(|_| fake.launches().len() == 1);
    fs::write(
        fake.launches()[0].cwd.join("a.txt"),
        lines.replace("l6", "L6"),
    )
    .expect("agent edit");
    fake.finish(0, None);
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| matches!(t.changes, Some(Changes::Ready { .. })))
    });
    // The user changes l4 and commits. The hunk of l6 has l4 in its context.
    fs::write(root.join("a.txt"), lines.replace("l4", "L4")).expect("user edit");
    git(&root, &["commit", "-q", "-am", "user"]);
    h.keys(":task-apply<CR>");
    assert!(
        message(&h).starts_with("E908") && message(&h).ends_with("(:task-apply! merges)"),
        "{}",
        message(&h)
    );
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").review,
        Review::Pending
    );
    h.keys(":task-apply!<CR>");
    let merged = lines.replace("l4", "L4").replace("l6", "L6");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read"),
        merged
    );
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").review,
        Review::Applied
    );
}

#[test]
fn discard_removes_the_worktree_and_the_branch() {
    let (mut h, fake, root) = setup("rv-discard");
    run_task(&mut h, &fake, 0);
    let worktree = fake.launches()[0].cwd.clone();
    h.keys(":task-discard<CR>");
    assert_eq!(message(&h), "task 1 discarded");
    assert!(gone(&worktree));
    let start = Instant::now();
    while !git(&root, &["branch", "--list", "lvi/*"]).is_empty() {
        assert!(start.elapsed() < Duration::from_secs(5), "the branch stays");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!root.join("new.txt").exists());
    assert!(
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .expect("task")
            .text(Instant::now())
            .contains("Changes: discarded")
    );
}

#[test]
fn the_errors() {
    let (mut h, fake, _root) = setup("rv-errors");
    h.keys(":task-diff<CR>");
    assert!(message(&h).starts_with("E911"));
    h.keys(":task-apply<CR>");
    assert!(message(&h).starts_with("E911"));
    h.keys(":ai wait<CR>");
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.worktree.is_some())
    });
    h.keys(":task-apply<CR>");
    assert!(
        message(&h).starts_with("E910: task 1 is still running"),
        "{}",
        message(&h)
    );
    h.keys(":task-discard<CR>");
    assert!(message(&h).starts_with("E910"));
    h.keys(":task-apply 9<CR>");
    assert_eq!(message(&h), "E905: no task 9");
    fake.finish(0, None);
}

#[test]
fn a_task_without_a_worktree_cannot_be_applied() {
    let mut h = Harness::with_agents("|", FakeAgent::new().spawner());
    h.keys(":ai go<CR>:task-apply 1<CR>");
    assert_eq!(message(&h), "E912: task 1 has no worktree");
}

#[test]
fn at_the_end_a_worktree_with_changes_becomes_a_branch() {
    let (mut h, fake, root) = setup("rv-quit-keep");
    run_task(&mut h, &fake, 0);
    let worktree = fake.launches()[0].cwd.clone();
    let notes = h.app.stop_all_tasks();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("lvi: task 1 changes are on the branch lvi/task-1-"),
        "{notes:?}"
    );
    assert!(!worktree.exists(), "the directory is gone");
    let branch = git(&root, &["branch", "--list", "lvi/*"]);
    let branch = branch.trim().trim_start_matches(['*', '+', ' ']);
    assert_eq!(
        git(&root, &["show", &format!("{branch}:new.txt")]),
        "agent\n"
    );
    assert!(
        !root.join("new.txt").exists(),
        "the working tree is not touched"
    );
}

#[test]
fn at_the_end_a_worktree_without_changes_is_removed() {
    let (mut h, fake, root) = setup("rv-quit-empty");
    h.keys(":ai look<CR>");
    h.wait_until(|_| fake.launches().len() == 1);
    fake.finish(0, None);
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| matches!(t.changes, Some(Changes::Ready { .. })))
    });
    let worktree = fake.launches()[0].cwd.clone();
    assert_eq!(h.app.stop_all_tasks(), Vec::<String>::new());
    assert!(!worktree.exists());
    assert_eq!(git(&root, &["branch", "--list", "lvi/*"]), "");
}

#[test]
fn at_the_end_applied_and_discarded_tasks_leave_nothing() {
    let (mut h, fake, root) = setup("rv-quit-decided");
    run_task(&mut h, &fake, 0);
    h.keys(":task-discard<CR>");
    assert!(gone(&fake.launches()[0].cwd));
    assert_eq!(h.app.stop_all_tasks(), Vec::<String>::new());
    // A thread removes the branch after the directory.
    let start = Instant::now();
    while !git(&root, &["branch", "--list", "lvi/*"]).is_empty() {
        assert!(start.elapsed() < Duration::from_secs(5), "the branch stays");
        std::thread::sleep(Duration::from_millis(20));
    }
}
