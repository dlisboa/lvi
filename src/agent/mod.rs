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

pub mod format;
pub mod prompt;
