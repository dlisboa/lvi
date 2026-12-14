//! Background agent tasks: the client side, like `lsp`.
//!
//! ```text
//! :ai ──▶ prompt::build ──▶ runner::start ──▶ child process
//!                                  reader threads ──▶ format::log_lines
//!                                  Event::Agent(id, AgentEvent) ──▶ main loop
//! ```
//!
//! This module never changes the `Editor`: `app::agent` applies what the
//! tasks send. It imports `config` and `lsp::json` (the JSON parser).
//! See `docs/agents.md`.

use crate::editor::tasks::WorktreeInfo;

pub mod format;
pub mod prompt;
pub mod runner;
pub mod worktree;

/// What a task reports to the main loop (`Event::Agent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentEvent {
    /// New lines for the log.
    Lines(Vec<String>),
    /// The process ended. `None` means status 0; the text says what failed.
    Done(Option<String>),
    /// The worktree of the task is ready, or why it is not.
    Worktree(Result<WorktreeInfo, String>),
    /// The files and the diff of the worktree, or why they are not
    /// available.
    Changes(Result<(Vec<(char, String)>, String), String>),
}
