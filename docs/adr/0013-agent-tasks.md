# ADR 0013: agent tasks run as child processes with the LSP pattern

## Context

The user wants to start a coding agent (Claude Code, Codex or another) from the editor and go on
editing. The editor must never wait for the agent, and the user must see the result later.

## Decision

- Run each task as a child process, in its own process group. Worker threads read its output and
  send `Event::Agent` to the main loop. This is the pattern of the LSP client (ADR 0002 and
  `docs/lsp.md`): the main thread owns all state and never blocks.
- Configure agents in Rust, as `ServerSpec` does (ADR 0004): a command with a `{prompt}` word.
  The defaults are `claude` and `codex`.
- The default isolation is `InPlace`: the agent edits the working tree, as the user would. lvi
  reloads the buffers that have no unsaved edits, and never changes a buffer in memory.
  `ReadOnly` is for questions. `Worktree` (an isolated `git worktree`) is opt-in for each agent.
- Add no crate. `std::process`, `std::thread` and the `git` program are enough. `/bin/kill` sends
  the signals, so `unsafe` stays in `src/term/sys.rs` and `src/testing/pty.rs`.
- Tests use an injected `Spawner` and a scripted fake agent, as the LSP tests do.

## Consequences

- With `InPlace`, the agent and the user can change the same file. The reload rule makes the
  result safe: a buffer with unsaved edits is never overwritten in memory. The user decides with
  `:e!` or a save.
- No process runs unless the user types `:ai`. Without a task, the editor does the same as before,
  including on the focus event.
- A background agent cannot answer a permission question, so its command must carry the
  permission flags. lvi adds none.
- `Worktree` isolation runs the git commands on threads, because they can take seconds in a large
  repository. The worktree has `HEAD`, not the uncommitted changes of the user. The user reads a
  diff and decides (`:task-apply`, `:task-discard`). Nothing applies by itself. At the end of the
  session, changes that nobody decided are committed to a branch `lvi/task-<id>-<time>`, so they
  survive.
- Stopping a task relies on the process group. A program that leaves the group escapes `:task-cancel`.
