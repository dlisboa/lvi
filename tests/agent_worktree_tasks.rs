//! Tasks with `Isolation::Worktree`: the agent runs in a worktree of a
//! real temporary repository, and the changes show up in the task.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use lvi::config::agents::Isolation;
use lvi::editor::tasks::{Changes, TaskId, TaskStatus};
use lvi::testing::fake_agent::FakeAgent;
use lvi::testing::harness::Harness;

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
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
        .status()
        .expect("git runs")
        .success();
    assert!(ok, "git {args:?}");
}

fn outside(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("lvi-tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a test directory");
    dir
}

/// A repository with `a.txt`, opened in an editor whose agents use worktrees.
fn setup(name: &str) -> (Harness, FakeAgent, PathBuf) {
    let root = outside(name);
    git(&root, &["init", "-q"]);
    fs::write(root.join("a.txt"), "one\n").expect("write");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let fake = FakeAgent::new();
    let mut h = Harness::with_agents("|", fake.spawner());
    h.app.editor.config.agents.agents[0].isolation = Isolation::Worktree;
    h.keys(&format!(":e {}<CR>", root.join("a.txt").display()));
    (h, fake, root)
}

fn task_text(h: &Harness) -> String {
    h.app
        .editor
        .tasks
        .get(TaskId(1))
        .expect("task")
        .text(Instant::now())
}

#[test]
fn the_agent_runs_in_the_worktree_and_the_changes_show() {
    let (mut h, fake, root) = setup("wt-task-run");
    h.keys(":ai add a file<CR>");
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").status,
        TaskStatus::Preparing
    );
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.status == TaskStatus::Running)
    });
    let launch = &fake.launches()[0];
    let canonical = |p: &Path| p.canonicalize().expect("the path exists");
    let cwd = canonical(&launch.cwd);
    assert!(
        cwd.starts_with(canonical(&root).join(".git/lvi/tasks")),
        "{cwd:?}"
    );
    assert!(launch.cwd.join("a.txt").exists());
    assert!(
        launch
            .prompt
            .contains(&format!("- Project root: {}", launch.cwd.display()))
    );
    fs::write(launch.cwd.join("new.txt"), "agent\n").expect("agent writes");
    fake.finish(0, None);
    h.wait_until(|h| {
        matches!(
            h.app
                .editor
                .tasks
                .get(TaskId(1))
                .and_then(|t| t.changes.clone()),
            Some(Changes::Ready { .. })
        )
    });
    let text = task_text(&h);
    assert!(text.contains("Changes: 1 files: A new.txt"), "{text}");
    assert!(text.contains("Worktree: "));
    assert!(
        !root.join("new.txt").exists(),
        "the working tree is not touched"
    );
}

#[test]
fn a_directory_without_git_fails_the_task() {
    let dir = outside("wt-task-nogit");
    fs::write(dir.join("a.txt"), "x\n").expect("write");
    let fake = FakeAgent::new();
    let mut h = Harness::with_agents("|", fake.spawner());
    h.app.editor.config.agents.agents[0].isolation = Isolation::Worktree;
    h.keys(&format!(":e {}<CR>:ai go<CR>", dir.join("a.txt").display()));
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| matches!(t.status, TaskStatus::Failed(_)))
    });
    let message = h.message().expect("a message");
    assert!(message.starts_with("task 1 failed: E900"), "{message}");
    assert_eq!(fake.launches().len(), 0);
}

#[test]
fn cancel_while_the_worktree_is_made_removes_it() {
    let (mut h, fake, root) = setup("wt-task-cancel");
    h.keys(":ai go<CR>:task-cancel<CR>");
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").status,
        TaskStatus::Cancelled
    );
    // The thread makes the worktree and reports it. The app removes it
    // again, because the task is cancelled. Give both a second.
    let tasks = root.join(".git/lvi/tasks");
    let start = Instant::now();
    loop {
        h.pump();
        let left = fs::read_dir(&tasks).map_or(0, Iterator::count);
        if left == 0 && start.elapsed() >= Duration::from_secs(1) {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(6),
            "the worktree stays: {left}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(fake.launches().len(), 0, "no process ran");
}
