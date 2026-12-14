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
use crate::config::agents::{AgentSpec, Isolation};
use crate::core::position::{last_line, line_end_char};
use crate::editor::AgentRequest;
use crate::editor::document::Document;
use crate::editor::lsp_state::Severity;
use crate::editor::message::{Level, Message};
use crate::editor::tasks::{TaskId, TaskStatus};
use crate::event::Event;
use crate::term::backend::Backend;

/// A task that waits for a place, or for its worktree.
#[derive(Debug, Clone)]
pub(super) struct Pending {
    pub(super) spec: AgentSpec,
    pub(super) prompt: String,
    pub(super) context: Context,
}

/// The processes of the tasks.
pub struct AgentRuntime {
    spawner: Spawner,
    pub(super) events: Sender<Event>,
    running: HashMap<TaskId, Handle>,
    /// Tasks whose worktree a thread makes now.
    pub(super) preparing: HashMap<TaskId, Pending>,
    queue: VecDeque<(TaskId, Pending)>,
}

impl std::fmt::Debug for AgentRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentRuntime")
            .field("running", &self.running.len())
            .field("preparing", &self.preparing.len())
            .field("queued", &self.queue.len())
            .finish_non_exhaustive()
    }
}

impl<B: Backend> App<B> {
    /// The terminal got the focus. With tasks, a file may have changed on
    /// disk: reload the clean buffers, warn for the others.
    pub(super) fn on_focus_gained(&mut self) {
        for doc in self.editor.docs.values_mut() {
            doc.refresh_git_branch();
        }
        if self.editor.tasks.all().is_empty() {
            return;
        }
        if let Some(message) = self.editor.reload_changed_files("on focus") {
            self.editor.message = Some(message);
        }
    }

    /// Turn the agent tasks on. The events of the tasks go to `events`,
    /// the channel of the main loop.
    pub fn enable_agents(&mut self, spawner: Spawner, events: Sender<Event>) {
        self.agents = Some(AgentRuntime {
            spawner,
            events,
            running: HashMap::new(),
            preparing: HashMap::new(),
            queue: VecDeque::new(),
        });
    }

    /// Run what an agent command asked for.
    pub(super) fn run_agent_request(&mut self, request: AgentRequest) {
        let result = match request {
            AgentRequest::Start {
                agent,
                prompt,
                lines,
            } => self.start_task(agent.as_deref(), &prompt, lines),
            AgentRequest::Cancel(id) => self.cancel_task(id),
            AgentRequest::Apply { id, three_way } => self.apply_task(id, three_way),
            AgentRequest::Discard(id) => self.discard_task(id),
        };
        if let Err(message) = result {
            self.editor.set_error(message);
        }
    }

    fn start_task(
        &mut self,
        agent: Option<&str>,
        prompt: &str,
        lines: Option<(usize, usize)>,
    ) -> Result<(), String> {
        if self.agents.is_none() {
            return Err("E902: agent tasks are off in this session".into());
        }
        let config = &self.editor.config.agents;
        let name = agent.unwrap_or(&config.default);
        let spec = config
            .find(name)
            .ok_or_else(|| format!("E901: no agent named {name}"))?
            .clone();
        let pending = Pending {
            context: self.context_here(lines),
            prompt: prompt.to_string(),
            spec: spec.clone(),
        };
        let id = self.editor.tasks.add(prompt, &spec.name, spec.isolation);
        if let Some(rt) = &mut self.agents {
            rt.queue.push_back((id, pending));
        }
        self.pump_tasks();
        let word = self.editor.tasks.get(id).map_or("", |t| t.status.word());
        let first = prompt.lines().next().unwrap_or("");
        self.editor.set_info(format!("task {id} {word}: {first}"));
        Ok(())
    }

    /// What lvi knows about the place of the user: the file, the cursor,
    /// the project root, the lines of the range (`lines`, from 0) and the
    /// diagnostics of the range, or of the cursor line.
    fn context_here(&self, lines: Option<(usize, usize)>) -> Context {
        let (view, doc) = self.editor.current();
        let pos = view.cursors.primary().pos.min(doc.text.len_chars());
        let line = doc.text.char_to_line(pos);
        let col = pos - doc.text.line_to_char(line);
        let root = project_root(doc.path.as_deref());
        let mut context = Context::new(doc.path.as_deref(), Some(&root), (line + 1, col + 1));
        let (first, last) = lines.unwrap_or((line, line));
        if lines.is_some() {
            let last = last.min(last_line(&doc.text));
            let from = doc.text.line_to_char(first.min(last));
            let to = line_end_char(&doc.text, last) + 1;
            let text = doc
                .text
                .slice(from..to.min(doc.text.len_chars()))
                .to_string();
            context.selection = Some((first + 1, last + 1, prompt::cap_selection(&text)));
        }
        context.diagnostics = diagnostics_in(doc, first, last);
        context
    }

    /// Start queued tasks while there is a free place.
    pub(super) fn pump_tasks(&mut self) {
        let max = self.editor.config.agents.max_parallel.max(1);
        loop {
            let Some(rt) = &mut self.agents else { return };
            if rt.running.len() + rt.preparing.len() >= max {
                return;
            }
            let Some((id, pending)) = rt.queue.pop_front() else {
                return;
            };
            if pending.spec.isolation == Isolation::Worktree {
                self.prepare_worktree(id, pending);
            } else {
                self.launch(id, &pending);
            }
        }
    }

    /// Start the process of task `id`. It runs in the project root, or in
    /// the worktree that the context names.
    pub(super) fn launch(&mut self, id: TaskId, pending: &Pending) {
        let now = self.clock.now();
        let cwd = pending
            .context
            .root
            .as_ref()
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
        let launch = Launch {
            spec: pending.spec.clone(),
            prompt: prompt::build(&pending.prompt, &pending.context),
            cwd,
        };
        let Some(rt) = &mut self.agents else { return };
        let started = runner::start(&rt.spawner, id, &launch, &rt.events);
        let Some(task) = self.editor.tasks.get_mut(id) else {
            return;
        };
        match started {
            Ok(handle) => {
                rt.running.insert(id, handle);
                task.status = TaskStatus::Running;
                task.started = Some(now);
            }
            Err(e) => {
                let why = format!("cannot start {}: {e}", launch.spec.program());
                self.fail_task(id, &why);
            }
        }
    }

    /// Mark task `id` failed before its process ran, and show why.
    pub(super) fn fail_task(&mut self, id: TaskId, why: &str) {
        let now = self.clock.now();
        if let Some(task) = self.editor.tasks.get_mut(id) {
            task.status = TaskStatus::Failed(why.to_string());
            task.ended = Some(now);
        }
        self.editor.set_error(format!("task {id} failed: {why}"));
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
            rt.preparing.remove(&id);
            if let Some(handle) = rt.running.get(&id) {
                handle.cancel();
            }
        }
        self.editor.set_info(format!("task {id} cancelled"));
        self.pump_tasks();
        Ok(())
    }

    /// Stop all running tasks, at the end of the session. Worktrees with
    /// changes become branches. Return a note for each branch, to print
    /// when the terminal is back.
    pub fn stop_all_tasks(&mut self) -> Vec<String> {
        if let Some(rt) = &mut self.agents {
            rt.queue.clear();
            rt.running.values().for_each(Handle::cancel);
        }
        self.finish_worktrees()
    }

    /// Apply one event of task `id`.
    pub(super) fn on_agent_event(&mut self, id: TaskId, event: AgentEvent) {
        match event {
            AgentEvent::Lines(lines) => self.editor.tasks.push_lines(id, lines),
            AgentEvent::Done(failure) => self.finish_task(id, failure),
            AgentEvent::Worktree(result) => self.on_worktree_ready(id, result),
            AgentEvent::Changes(result) => self.on_changes(id, result),
        }
    }

    /// The process of `id` ended. A cancelled task stays cancelled. The
    /// files that the task changed on disk reload (`Editor::reload_changed_files`).
    fn finish_task(&mut self, id: TaskId, failure: Option<String>) {
        let now = self.clock.now();
        if let Some(rt) = &mut self.agents {
            rt.running.remove(&id);
        }
        self.pump_tasks();
        let Some(task) = self.editor.tasks.get_mut(id) else {
            return;
        };
        let cancelled = task.status == TaskStatus::Cancelled;
        if !cancelled {
            task.ended = Some(now);
            task.status = failure.map_or(TaskStatus::Done, TaskStatus::Failed);
        }
        let first = task.prompt.lines().next().unwrap_or("").to_string();
        let status = task.status.clone();
        self.start_changes(id);
        let reload = self.editor.reload_changed_files(&format!("task {id}"));
        let ending = match status {
            _ if cancelled => None,
            TaskStatus::Failed(why) => Some(Message {
                text: format!("task {id} failed: {why} (:tasks)"),
                level: Level::Error,
            }),
            _ => Some(Message {
                text: format!("task {id} done: {first} (:tasks)"),
                level: Level::Info,
            }),
        };
        if let Some(message) = join_messages(ending, reload) {
            self.editor.message = Some(message);
        }
    }
}

/// Both messages in one line, with the higher level.
fn join_messages(first: Option<Message>, second: Option<Message>) -> Option<Message> {
    match (first, second) {
        (Some(a), Some(b)) => Some(Message {
            text: format!("{}; {}", a.text, b.text),
            level: if (b.level as u8) > (a.level as u8) {
                b.level
            } else {
                a.level
            },
        }),
        (a, b) => a.or(b),
    }
}

/// The diagnostics of `doc` on lines `first` to `last` (from 0), as text
/// for the agent: `line 4: error: message (source code)`.
fn diagnostics_in(doc: &Document, first: usize, last: usize) -> Vec<String> {
    doc.diagnostics
        .iter()
        .filter_map(|d| {
            let line = doc.text.char_to_line(d.range.0.min(doc.text.len_chars()));
            if line < first || line > last {
                return None;
            }
            let sev = match d.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
                Severity::Info => "info",
                Severity::Hint => "hint",
            };
            let origin = [d.source.as_deref(), d.code.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            let origin = if origin.is_empty() {
                String::new()
            } else {
                format!(" ({origin})")
            };
            Some(format!("line {}: {sev}: {}{origin}", line + 1, d.message))
        })
        .take(prompt::DIAGNOSTICS_CAP)
        .collect()
}

/// The project root of `path`: the nearest directory above it that has a
/// `.git`. A file outside any repository has its own directory as root.
/// A buffer without a path has the current directory.
fn project_root(path: Option<&Path>) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(dir) = path
        .and_then(|p| std::path::absolute(p).ok())
        .and_then(|p| p.parent().map(Path::to_path_buf))
    else {
        return nearest_git_root(&cwd).unwrap_or(cwd);
    };
    nearest_git_root(&dir).unwrap_or(dir)
}

/// The nearest directory at or above `dir` that has a `.git`.
fn nearest_git_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}
