//! The agent tasks that the editor knows: their status and their logs.
//!
//! `app::agent` is the only code that changes a `TaskList`. The UI reads
//! it: the status line counts the tasks, the picker lists them and the
//! task window shows a log. See `docs/agents.md`.

use std::fmt::Write;
use std::path::PathBuf;
use std::time::Instant;

use crate::config::agents::Isolation;

/// The id of a task. Ids start at 1 and only grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(pub u32);

impl std::fmt::Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Where a task is in its life.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    /// Waits for a free place (`AgentConfig::max_parallel`).
    Queued,
    /// The worktree of the task is made (`Isolation::Worktree`).
    Preparing,
    /// The process runs.
    Running,
    /// The process exited with status 0.
    Done,
    /// The process failed. The text says why.
    Failed(String),
    /// The user cancelled the task.
    Cancelled,
}

impl TaskStatus {
    /// True for `Queued` and `Running`.
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            TaskStatus::Queued | TaskStatus::Preparing | TaskStatus::Running
        )
    }

    /// One word for the picker and the task window.
    pub fn word(&self) -> &'static str {
        match self {
            TaskStatus::Queued => "queued",
            TaskStatus::Preparing => "preparing",
            TaskStatus::Running => "running",
            TaskStatus::Done => "done",
            TaskStatus::Failed(_) => "failed",
            TaskStatus::Cancelled => "cancelled",
        }
    }
}

/// The `git worktree` of a task with `Isolation::Worktree` (`agent::worktree`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    /// The root of the main working tree.
    pub root: PathBuf,
    /// The directory of the worktree. The agent runs here.
    pub path: PathBuf,
    /// The branch of the worktree.
    pub branch: String,
    /// The commit that the worktree started from.
    pub base: String,
}

/// What the user did with the changes of a worktree task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Review {
    /// The task has no worktree.
    None,
    /// The worktree exists. The user has not decided.
    Pending,
    /// `:task-apply` applied the changes. The worktree is gone.
    Applied,
    /// `:task-discard` removed the worktree and the branch.
    Discarded,
}

/// The changes of a worktree task, after it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changes {
    /// A background thread still computes them.
    Computing,
    /// The files (`M`, `A`, `D` and the path) and the diff text.
    Ready {
        /// One entry for each changed file.
        files: Vec<(char, String)>,
        /// The diff, for `:task-diff`.
        diff: String,
    },
    /// Why they are not available.
    Failed(String),
}

/// One task: a prompt that an agent works on.
#[derive(Debug, Clone)]
pub struct Task {
    /// The id.
    pub id: TaskId,
    /// The prompt of the user (without the context lvi adds).
    pub prompt: String,
    /// The name of the agent.
    pub agent: String,
    /// How the task treats the files.
    pub isolation: Isolation,
    /// The status.
    pub status: TaskStatus,
    /// The lines of the log, oldest first.
    pub log: Vec<String>,
    /// How many old lines the cap removed.
    pub dropped: usize,
    /// The size of `log` in bytes.
    bytes: usize,
    /// When the process started.
    pub started: Option<Instant>,
    /// When the process ended.
    pub ended: Option<Instant>,
    /// The worktree, for a task with `Isolation::Worktree`.
    pub worktree: Option<WorktreeInfo>,
    /// What the user did with the worktree.
    pub review: Review,
    /// The changes in the worktree, once the process ended.
    pub changes: Option<Changes>,
    /// Grows each time the task changes, so that a window knows when to
    /// show the text again.
    pub rev: u64,
}

impl Task {
    /// The seconds from the start to the end (or to `now`).
    pub fn elapsed_secs(&self, now: Instant) -> u64 {
        let Some(start) = self.started else {
            return 0;
        };
        self.ended
            .unwrap_or(now)
            .saturating_duration_since(start)
            .as_secs()
    }

    /// The text of the diff window (`:task-diff`).
    pub fn diff_text(&self) -> String {
        match (&self.worktree, &self.changes) {
            (None, _) => "This task has no worktree.\n".into(),
            (_, Some(Changes::Ready { diff, .. })) if !diff.is_empty() => diff.clone(),
            (_, Some(Changes::Ready { .. })) => "The task changed no file.\n".into(),
            (_, Some(Changes::Failed(why))) => format!("No diff: {why}\n"),
            _ => "The diff is not ready yet. The task has not ended.\n".into(),
        }
    }

    /// The lines about the worktree and its changes, or nothing.
    fn worktree_text(&self) -> String {
        let Some(wt) = &self.worktree else {
            return String::new();
        };
        let mut out = format!("Worktree: {} (branch {})\n", wt.path.display(), wt.branch);
        let changes = match (&self.review, &self.changes) {
            (Review::Applied, _) => "applied to the working tree".to_string(),
            (Review::Discarded, _) => "discarded".to_string(),
            (_, None) => "the task has not ended".to_string(),
            (_, Some(Changes::Computing)) => "computing…".to_string(),
            (_, Some(Changes::Failed(why))) => format!("not available: {why}"),
            (_, Some(Changes::Ready { files, .. })) if files.is_empty() => "none".to_string(),
            (_, Some(Changes::Ready { files, .. })) => {
                let list: Vec<String> = files.iter().map(|(s, p)| format!("{s} {p}")).collect();
                format!(
                    "{} files: {} (:task-diff :task-apply :task-discard)",
                    files.len(),
                    list.join(", ")
                )
            }
        };
        let _ = write!(out, "Changes: {changes}\n\n");
        out
    }

    /// The text of the task window: a heading, the facts, the log.
    pub fn text(&self, now: Instant) -> String {
        let mut out = format!(
            "# Task {}: {}\n\nAgent: {} · {} · {} s\n\n",
            self.id,
            self.prompt.lines().next().unwrap_or(""),
            self.agent,
            self.status.word(),
            self.elapsed_secs(now),
        );
        if let TaskStatus::Failed(why) = &self.status {
            let _ = write!(out, "Failed: {why}\n\n");
        }
        out.push_str(&self.worktree_text());
        if self.dropped > 0 {
            let _ = writeln!(out, "[{} lines dropped]", self.dropped);
        }
        for line in &self.log {
            out.push_str(line);
            out.push('\n');
        }
        out
    }
}

/// The largest log of one task, in bytes.
pub const LOG_CAP: usize = 2 << 20;

/// All tasks of this editor, oldest first.
#[derive(Debug, Clone)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
    cap: usize,
}

impl Default for TaskList {
    fn default() -> Self {
        TaskList::with_cap(LOG_CAP)
    }
}

impl TaskList {
    /// A list whose logs hold at most `cap` bytes.
    pub fn with_cap(cap: usize) -> Self {
        TaskList {
            tasks: Vec::new(),
            next_id: 1,
            cap,
        }
    }

    /// Add a queued task. Return its id.
    pub fn add(&mut self, prompt: &str, agent: &str, isolation: Isolation) -> TaskId {
        let id = TaskId(self.next_id);
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            prompt: prompt.to_string(),
            agent: agent.to_string(),
            isolation,
            status: TaskStatus::Queued,
            log: Vec::new(),
            dropped: 0,
            bytes: 0,
            started: None,
            ended: None,
            worktree: None,
            review: Review::None,
            changes: None,
            rev: 0,
        });
        id
    }

    /// All tasks, oldest first.
    pub fn all(&self) -> &[Task] {
        &self.tasks
    }

    /// The task `id`.
    pub fn get(&self, id: TaskId) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    /// The task `id`, to change. It counts as a change: `Task::rev` grows.
    pub fn get_mut(&mut self, id: TaskId) -> Option<&mut Task> {
        let task = self.tasks.iter_mut().find(|t| t.id == id)?;
        task.rev += 1;
        Some(task)
    }

    /// The newest task whose worktree waits for the user.
    pub fn newest_pending_review(&self) -> Option<TaskId> {
        self.tasks
            .iter()
            .rev()
            .find(|t| t.review == Review::Pending)
            .map(|t| t.id)
    }

    /// The newest task that is not over.
    pub fn newest_active(&self) -> Option<TaskId> {
        self.tasks
            .iter()
            .rev()
            .find(|t| t.status.is_active())
            .map(|t| t.id)
    }

    /// How many tasks run or wait, how many are done, how many failed.
    pub fn counts(&self) -> (usize, usize, usize) {
        let mut out = (0, 0, 0);
        for t in &self.tasks {
            match t.status {
                TaskStatus::Queued | TaskStatus::Preparing | TaskStatus::Running => out.0 += 1,
                TaskStatus::Done => out.1 += 1,
                TaskStatus::Failed(_) => out.2 += 1,
                TaskStatus::Cancelled => {}
            }
        }
        out
    }

    /// Add `lines` to the log of task `id`. If the log gets over the cap,
    /// the oldest lines go.
    pub fn push_lines(&mut self, id: TaskId, lines: Vec<String>) {
        let cap = self.cap;
        let Some(task) = self.get_mut(id) else {
            return;
        };
        for line in lines {
            task.bytes += line.len() + 1;
            task.log.push(line);
        }
        let mut cut = 0;
        while task.bytes > cap && cut + 1 < task.log.len() {
            task.bytes -= task.log[cut].len() + 1;
            cut += 1;
        }
        task.log.drain(..cut);
        task.dropped += cut;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> (TaskList, TaskId) {
        let mut list = TaskList::with_cap(20);
        let id = list.add("fix it\nplease", "claude", Isolation::InPlace);
        (list, id)
    }

    #[test]
    fn ids_grow_and_new_tasks_wait() {
        let (mut list, first) = list();
        let second = list.add("b", "codex", Isolation::ReadOnly);
        assert_eq!((first, second), (TaskId(1), TaskId(2)));
        assert_eq!(
            list.get(first).map(|t| &t.status),
            Some(&TaskStatus::Queued)
        );
        assert_eq!(list.newest_active(), Some(second));
        assert_eq!(list.counts(), (2, 0, 0));
    }

    #[test]
    fn counts_by_status() {
        let (mut list, a) = list();
        let b = list.add("b", "x", Isolation::InPlace);
        let c = list.add("c", "x", Isolation::InPlace);
        let d = list.add("d", "x", Isolation::InPlace);
        list.get_mut(a).expect("a").status = TaskStatus::Done;
        list.get_mut(b).expect("b").status = TaskStatus::Failed("exit 2".into());
        list.get_mut(c).expect("c").status = TaskStatus::Cancelled;
        list.get_mut(d).expect("d").status = TaskStatus::Running;
        assert_eq!(list.counts(), (1, 1, 1));
        assert_eq!(list.newest_active(), Some(d));
    }

    #[test]
    fn the_log_cap_drops_the_oldest_lines() {
        let (mut list, id) = list();
        for n in 0..10 {
            list.push_lines(id, vec![format!("line {n}")]);
        }
        let task = list.get(id).expect("task");
        assert!(task.dropped > 0);
        assert_eq!(task.log.last().map(String::as_str), Some("line 9"));
        assert_eq!(task.log.len() + task.dropped, 10);
        assert!(task.text(Instant::now()).contains("lines dropped]"));
    }

    #[test]
    fn one_line_over_the_cap_stays() {
        let (mut list, id) = list();
        list.push_lines(id, vec!["x".repeat(100)]);
        assert_eq!(list.get(id).expect("task").log.len(), 1);
    }

    #[test]
    fn text_has_heading_status_and_log() {
        let (mut list, id) = list();
        list.push_lines(id, vec!["hello".into()]);
        list.get_mut(id).expect("task").status = TaskStatus::Failed("exit 2".into());
        let text = list.get(id).expect("task").text(Instant::now());
        assert!(text.starts_with("# Task 1: fix it\n"));
        assert!(text.contains("Agent: claude · failed · 0 s"));
        assert!(text.contains("Failed: exit 2"));
        assert!(text.ends_with("hello\n"));
    }
}
