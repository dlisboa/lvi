//! Tasks with `Isolation::Worktree`: make the worktree on a thread, run
//! the agent in it, and find its changes on a thread when it ends.
//!
//! ```text
//! pump_tasks ─▶ prepare_worktree (status Preparing, thread: worktree::create)
//! Event(Worktree(Ok)) ─▶ launch in the worktree (status Running)
//! Event(Done) ─▶ start_changes (thread: worktree::changes)
//! Event(Changes) ─▶ Task::changes, shown in the task window
//! ```
//!
//! `git worktree add` can take seconds in a large repository, and
//! `git add -A` too, so the main thread runs none of them.

use std::path::Path;
use std::thread;

use super::App;
use super::agent::Pending;
use crate::agent::{AgentEvent, worktree};
use crate::editor::tasks::{Changes, Review, TaskId, TaskStatus, WorktreeInfo};
use crate::event::Event;
use crate::term::backend::Backend;

impl<B: Backend> App<B> {
    /// Start a thread that makes the worktree of task `id`.
    pub(super) fn prepare_worktree(&mut self, id: TaskId, pending: Pending) {
        let Some(rt) = &mut self.agents else { return };
        let root = pending.context.root.clone().unwrap_or_else(|| ".".into());
        let events = rt.events.clone();
        rt.preparing.insert(id, pending);
        if let Some(task) = self.editor.tasks.get_mut(id) {
            task.status = TaskStatus::Preparing;
        }
        thread::spawn(move || {
            let result = worktree::create(Path::new(&root), id);
            let _ = events.send(Event::Agent(id, AgentEvent::Worktree(result)));
        });
    }

    /// The thread made the worktree, or failed. A task that the user
    /// cancelled meanwhile gets its worktree removed again.
    pub(super) fn on_worktree_ready(&mut self, id: TaskId, result: Result<WorktreeInfo, String>) {
        let pending = self.agents.as_mut().and_then(|rt| rt.preparing.remove(&id));
        let Some(mut pending) = pending else {
            if let Ok(info) = result {
                thread::spawn(move || worktree::remove(&info));
            }
            return;
        };
        match result {
            Err(why) => {
                self.fail_task(id, &why);
                self.pump_tasks();
            }
            Ok(info) => {
                pending.context.root = Some(info.path.to_string_lossy().into_owned());
                if let Some(task) = self.editor.tasks.get_mut(id) {
                    task.worktree = Some(info);
                    task.review = Review::Pending;
                }
                self.launch(id, &pending);
            }
        }
    }

    /// The process of task `id` ended. If it has a worktree, find its
    /// changes on a thread.
    pub(super) fn start_changes(&mut self, id: TaskId) {
        let Some(info) = self.editor.tasks.get(id).and_then(|t| t.worktree.clone()) else {
            return;
        };
        let Some(rt) = &self.agents else { return };
        let events = rt.events.clone();
        if let Some(task) = self.editor.tasks.get_mut(id) {
            task.changes = Some(Changes::Computing);
        }
        thread::spawn(move || {
            let result = worktree::changes(&info);
            let _ = events.send(Event::Agent(id, AgentEvent::Changes(result)));
        });
    }

    /// At the end of the session: remove the worktrees that have no
    /// changes, and commit the others to their branch and remove the
    /// directory. Return one note for each kept branch, for the user.
    pub(super) fn finish_worktrees(&mut self) -> Vec<String> {
        let waiting: Vec<(TaskId, String, WorktreeInfo)> = self
            .editor
            .tasks
            .all()
            .iter()
            .filter(|t| t.review == Review::Pending)
            .filter_map(|t| Some((t.id, t.prompt.clone(), t.worktree.clone()?)))
            .collect();
        let mut notes = Vec::new();
        for (id, prompt, info) in waiting {
            let first = prompt.lines().next().unwrap_or("");
            let empty = matches!(worktree::changes(&info), Ok((files, _)) if files.is_empty());
            if empty {
                let _ = worktree::remove(&info);
                continue;
            }
            let note = match worktree::keep(&info, &format!("lvi task {id}: {first}")) {
                Ok(()) => format!(
                    "lvi: task {id} changes are on the branch {} (git diff {}...{})",
                    info.branch,
                    &info.base[..info.base.len().min(8)],
                    info.branch
                ),
                Err(why) => format!(
                    "lvi: task {id} changes stay in {} ({why})",
                    info.path.display()
                ),
            };
            notes.push(note);
        }
        notes
    }

    /// The worktree task that `id` names, or the newest one to review. It
    /// must have ended and not been decided.
    fn reviewable(&self, id: Option<TaskId>) -> Result<(TaskId, WorktreeInfo), String> {
        let tasks = &self.editor.tasks;
        let id = id
            .or_else(|| tasks.newest_pending_review())
            .ok_or("E911: no worktree task waits for review")?;
        let task = tasks.get(id).ok_or_else(|| format!("E905: no task {id}"))?;
        let Some(info) = &task.worktree else {
            return Err(format!("E912: task {id} has no worktree"));
        };
        match task.review {
            Review::Applied => Err(format!("E913: task {id} is already applied")),
            Review::Discarded => Err(format!("E913: task {id} is already discarded")),
            _ if task.status.is_active() => Err(format!(
                "E910: task {id} is still running (:task-cancel stops it)"
            )),
            _ => Ok((id, info.clone())),
        }
    }

    /// `:task-apply`: apply the changes to the working tree, delete the
    /// worktree, and reload the buffers.
    pub(super) fn apply_task(&mut self, id: Option<TaskId>, three_way: bool) -> Result<(), String> {
        let (id, info) = self.reviewable(id)?;
        worktree::apply(&info, three_way).map_err(|why| {
            if why.starts_with("E908") && !three_way {
                format!("{why} (:task-apply! merges)")
            } else {
                why
            }
        })?;
        let files = match self.editor.tasks.get(id).and_then(|t| t.changes.clone()) {
            Some(Changes::Ready { files, .. }) => files.len(),
            _ => 0,
        };
        if let Some(task) = self.editor.tasks.get_mut(id) {
            task.review = Review::Applied;
        }
        thread::spawn(move || worktree::remove(&info));
        let text = format!("task {id} applied: {files} files");
        let reload = self.editor.reload_changed_files(&format!("task {id}"));
        let note = reload.map_or(String::new(), |m| format!("; {}", m.text));
        self.editor.set_info(format!("{text}{note}"));
        Ok(())
    }

    /// `:task-discard`: delete the worktree and its branch.
    pub(super) fn discard_task(&mut self, id: Option<TaskId>) -> Result<(), String> {
        let (id, info) = self.reviewable(id)?;
        if let Some(task) = self.editor.tasks.get_mut(id) {
            task.review = Review::Discarded;
        }
        thread::spawn(move || worktree::remove(&info));
        self.editor.set_info(format!("task {id} discarded"));
        Ok(())
    }

    /// The thread found the changes of task `id`, or failed.
    pub(super) fn on_changes(
        &mut self,
        id: TaskId,
        result: Result<(Vec<(char, String)>, String), String>,
    ) {
        let Some(task) = self.editor.tasks.get_mut(id) else {
            return;
        };
        if task.review != Review::Pending {
            return;
        }
        task.changes = Some(match result {
            Ok((files, diff)) => Changes::Ready { files, diff },
            Err(why) => Changes::Failed(why),
        });
    }
}
