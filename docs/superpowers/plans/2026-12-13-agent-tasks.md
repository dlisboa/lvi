# lvi: agent tasks (plan)

Spec: `docs/superpowers/specs/2026-12-13-agent-tasks.md`. Branch: `feat/agent-tasks`.
Each task: write the failing test, make it pass, run `cargo xtask check`, commit, push.

## Phase 1: tasks that run in the background

- [x] 1.1 Config: `config::agents` (`AgentConfig`, `AgentSpec`, `Isolation`, `OutputFormat`,
      `PromptVia`), defaults for `claude` and `codex`, field `Config.agents`.
- [x] 1.2 `agent::format` (stream-JSON and plain lines) and `agent::prompt`.
- [x] 1.3 `editor::tasks` (`TaskList`, `Task`, status, log cap) and `Event::Agent`.
- [x] 1.4 `agent::runner` (spawn, process group, reader threads, `Spawner`, cancel) and the fake
      spawner in `testing`.
- [ ] 1.5 `app::agent` (start, queue by `max_parallel`, events, cancel, quit) and the ex commands
      `:ai`, `:tasks`, `:task-open`, `:task-cancel`.
- [ ] 1.6 UI: statusline segment `Agents`, `PickerRequest::Tasks`, the task window, `<Space>a`.
- [ ] 1.7 Changes on disk: reload clean buffers, warn for dirty ones.
- [ ] 1.8 Help pages, `docs/agents.md`, ADR 0013, reference docs, walkthrough check.

## Phase 2: worktrees, diffs and more context

- [ ] 2.1 `agent::worktree` (create, diff, apply, remove) with tests on a temporary git repository.
- [ ] 2.2 Run `Worktree` tasks in the worktree; show the changed files in the task window.
- [ ] 2.3 `:task-diff` (diff window with highlighting), `:task-apply`, `:task-discard`.
- [ ] 2.4 Context: the range of `:{range}ai` and the diagnostics of the cursor line.
- [ ] 2.5 Clean-up at quit; docs, help pages and ADR update.
