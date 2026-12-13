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
