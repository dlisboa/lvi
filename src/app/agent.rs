//! The app side of the agent tasks: apply what the tasks report.
//!
//! `Event::Agent` comes from the reader threads of `agent::runner`. This
//! module is the only code that changes `Editor::tasks`.

use super::App;
use crate::agent::AgentEvent;
use crate::editor::tasks::{TaskId, TaskStatus};
use crate::term::backend::Backend;

impl<B: Backend> App<B> {
    /// Apply one event of task `id`.
    pub(super) fn on_agent_event(&mut self, id: TaskId, event: AgentEvent) {
        match event {
            AgentEvent::Lines(lines) => self.editor.tasks.push_lines(id, lines),
            AgentEvent::Done(failure) => self.finish_task(id, failure),
        }
    }

    /// The process of `id` ended. A cancelled task stays cancelled.
    fn finish_task(&mut self, id: TaskId, failure: Option<String>) {
        let now = self.clock.now();
        let Some(task) = self.editor.tasks.get_mut(id) else {
            return;
        };
        task.ended = Some(now);
        if task.status == TaskStatus::Cancelled {
            return;
        }
        task.status = match failure {
            None => TaskStatus::Done,
            Some(why) => TaskStatus::Failed(why),
        };
        let first = task.prompt.lines().next().unwrap_or("").to_string();
        match &task.status {
            TaskStatus::Done => {
                let text = format!("task {id} done: {first} (:tasks)");
                self.editor.set_info(text);
            }
            TaskStatus::Failed(why) => {
                let text = format!("task {id} failed: {why} (:tasks)");
                self.editor.set_error(text);
            }
            _ => {}
        }
    }
}
