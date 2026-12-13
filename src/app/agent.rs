//! The app side of the agent tasks: start them, keep `max_parallel` of
//! them running, apply what they report and stop them.
//!
//! `Event::Agent` comes from the threads of `agent::runner`. This module
//! is the only code that changes `Editor::tasks`.
//!
//! ```text
//! :ai ─▶ add (Queued) ─▶ queue ─▶ pump_tasks ─▶ runner::start ─▶ Running
//! Event::Agent(Done) ─▶ Done / Failed ─▶ pump_tasks (the next queued task)
//! :task-cancel ─▶ Cancelled (the exit that follows does not change it)
//! ```

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use super::App;
use crate::agent::AgentEvent;
use crate::agent::prompt::{self, Context};
use crate::agent::runner::{self, Handle, Launch, Spawner};
use crate::editor::AgentRequest;
use crate::editor::tasks::{TaskId, TaskStatus};
use crate::event::Event;
use crate::term::backend::Backend;

/// The processes of the tasks.
pub struct AgentRuntime {
    spawner: Spawner,
    events: Sender<Event>,
    running: HashMap<TaskId, Handle>,
    queue: VecDeque<(TaskId, Launch)>,
}

impl std::fmt::Debug for AgentRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentRuntime")
            .field("running", &self.running.len())
            .field("queued", &self.queue.len())
            .finish_non_exhaustive()
    }
}

impl<B: Backend> App<B> {
    /// Turn the agent tasks on. The events of the tasks go to `events`,
    /// the channel of the main loop.
    pub fn enable_agents(&mut self, spawner: Spawner, events: Sender<Event>) {
        self.agents = Some(AgentRuntime {
            spawner,
            events,
            running: HashMap::new(),
            queue: VecDeque::new(),
        });
    }

    /// Run what `:ai` or `:task-cancel` asked for.
    pub(super) fn run_agent_request(&mut self, request: AgentRequest) {
        let result = match request {
            AgentRequest::Start { agent, prompt } => self.start_task(agent.as_deref(), &prompt),
            AgentRequest::Cancel(id) => self.cancel_task(id),
        };
        if let Err(message) = result {
            self.editor.set_error(message);
        }
    }

    fn start_task(&mut self, agent: Option<&str>, prompt: &str) -> Result<(), String> {
        if self.agents.is_none() {
            return Err("E902: agent tasks are off in this session".into());
        }
        let config = &self.editor.config.agents;
        let name = agent.unwrap_or(&config.default);
        let spec = config
            .find(name)
            .ok_or_else(|| format!("E901: no agent named {name}"))?
            .clone();
        let launch = self.launch_for(spec.clone(), prompt);
        let id = self.editor.tasks.add(prompt, &spec.name, spec.isolation);
        if let Some(rt) = &mut self.agents {
            rt.queue.push_back((id, launch));
        }
        self.pump_tasks();
        let word = self.editor.tasks.get(id).map_or("", |t| t.status.word());
        let first = prompt.lines().next().unwrap_or("");
        self.editor.set_info(format!("task {id} {word}: {first}"));
        Ok(())
    }

    /// The launch of `spec` for the focused buffer.
    fn launch_for(&self, spec: crate::config::agents::AgentSpec, prompt: &str) -> Launch {
        let (view, doc) = self.editor.current();
        let pos = view.cursors.primary().pos.min(doc.text.len_chars());
        let line = doc.text.char_to_line(pos);
        let col = pos - doc.text.line_to_char(line);
        let root = project_root(doc.path.as_deref());
        let context = Context::new(doc.path.as_deref(), Some(&root), (line + 1, col + 1));
        Launch {
            spec,
            prompt: prompt::build(prompt, &context),
            cwd: root,
        }
    }

    /// Start queued tasks while there is a free place.
    fn pump_tasks(&mut self) {
        let max = self.editor.config.agents.max_parallel.max(1);
        let now = self.clock.now();
        loop {
            let Some(rt) = &mut self.agents else { return };
            if rt.running.len() >= max {
                return;
            }
            let Some((id, launch)) = rt.queue.pop_front() else {
                return;
            };
            let started = runner::start(&rt.spawner, id, &launch, &rt.events);
            let Some(task) = self.editor.tasks.get_mut(id) else {
                continue;
            };
            match started {
                Ok(handle) => {
                    rt.running.insert(id, handle);
                    task.status = TaskStatus::Running;
                    task.started = Some(now);
                }
                Err(e) => {
                    let why = format!("cannot start {}: {e}", launch.spec.program());
                    task.status = TaskStatus::Failed(why.clone());
                    task.ended = Some(now);
                    self.editor.set_error(format!("task {id} failed: {why}"));
                }
            }
        }
    }

    fn cancel_task(&mut self, id: Option<TaskId>) -> Result<(), String> {
        let id = id
            .or_else(|| self.editor.tasks.newest_active())
            .ok_or("E904: no task to stop")?;
        let now = self.clock.now();
        let task = self
            .editor
            .tasks
            .get_mut(id)
            .ok_or_else(|| format!("E905: no task {id}"))?;
        if !task.status.is_active() {
            return Err(format!("E906: task {id} is not running"));
        }
        task.status = TaskStatus::Cancelled;
        task.ended = Some(now);
        if let Some(rt) = &mut self.agents {
            rt.queue.retain(|(queued, _)| *queued != id);
            if let Some(handle) = rt.running.get(&id) {
                handle.cancel();
            }
        }
        self.editor.set_info(format!("task {id} cancelled"));
        self.pump_tasks();
        Ok(())
    }

    /// Stop all running tasks, at the end of the session.
    pub fn stop_all_tasks(&mut self) {
        if let Some(rt) = &mut self.agents {
            rt.queue.clear();
            rt.running.values().for_each(Handle::cancel);
        }
    }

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
        if let Some(rt) = &mut self.agents {
            rt.running.remove(&id);
        }
        self.pump_tasks();
        let Some(task) = self.editor.tasks.get_mut(id) else {
            return;
        };
        if task.status == TaskStatus::Cancelled {
            return;
        }
        task.ended = Some(now);
        task.status = failure.map_or(TaskStatus::Done, TaskStatus::Failed);
        let first = task.prompt.lines().next().unwrap_or("").to_string();
        match task.status.clone() {
            TaskStatus::Failed(why) => {
                self.editor
                    .set_error(format!("task {id} failed: {why} (:tasks)"));
            }
            _ => self
                .editor
                .set_info(format!("task {id} done: {first} (:tasks)")),
        }
    }
}

/// The project root of `path`: the nearest directory above it that has a
/// `.git`. Without one, the current directory.
fn project_root(path: Option<&Path>) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let start = path
        .and_then(|p| std::path::absolute(p).ok())
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| cwd.clone());
    start
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .map_or(cwd, Path::to_path_buf)
}
