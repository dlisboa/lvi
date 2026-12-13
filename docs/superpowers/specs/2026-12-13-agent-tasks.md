# lvi: agent tasks (design)

Status: phases 1 and 2 built · 2026-12-13 · Branch: `feat/agent-tasks`

## 1. Goal

The user types `:ai fix the bug in this function`. A coding agent (Claude Code, Codex or any
program) runs in the background. The user keeps editing. The editor never waits for the agent.
The user sees the status of each task and its output when they want to.

## 2. Decisions

| Decision | Choice |
|---|---|
| Default isolation | **InPlace**: the agent edits the working tree. |
| Other isolation | `ReadOnly` (questions) and `Worktree` (phase 2, opt-in for each agent). |
| Agents | Configured in Rust (ADR 0004), like `ServerSpec`: a command with a `{prompt}` placeholder. |
| Threads | The LSP pattern: worker threads only send `Event`s. The main thread owns all state. |
| Crates | None. `std::process`, `std::thread` and the `git` program. |
| Auto apply | Never. In `Worktree` mode the user applies a diff. In `InPlace` the agent has already written. |

## 3. User interface

| Command | Alias | Effect |
|---|---|---|
| `:ai {prompt}` | `:agent` | Start a task with the default agent. |
| `:ai @name {prompt}` | | Start a task with the agent `name`. |
| `:{range}ai {prompt}` | | Same, and add the lines of the range to the prompt. A visual selection is a range. |
| `:tasks` | `:task-list` | Picker of all tasks. The preview pane shows the output. `<CR>` opens the task. |
| `:task-open [id]` | | Open the task in a read-only window. The text grows while the task runs. |
| `:task-cancel [id]` | | Kill the task. Without an id: the task of the focused task window, else the newest running task. |
| `:task-diff [id]` | | Show the diff of a worktree task. |
| `:task-apply[!] [id]` | | Apply the diff of a `Worktree` task to the working tree. With `!`, merge with `--3way`. |
| `:task-discard [id]` | | Delete the worktree of a task. |

Status line: segment `Agents` shows `⟳2 ✓1 ✗1`: running, done, failed. It is empty with no tasks.
When a task ends, the message line says `task 3 done: fix the bug (:tasks)`.

Default key: `<Space>t` opens `:tasks` (`<Space>a` is code actions).

## 4. Configuration

```rust
pub struct AgentConfig {
    pub agents: Vec<AgentSpec>,
    /// The name of the agent that `:ai` uses without `@name`.
    pub default: String,
    /// At most this many tasks run at the same time. More tasks wait.
    pub max_parallel: usize,
}

pub struct AgentSpec {
    pub name: String,                 // "claude"
    pub command: Vec<String>,         // ["claude", "-p", "{prompt}", ...]
    pub prompt_via: PromptVia,        // Arg ({prompt} in command) or Stdin
    pub output: OutputFormat,         // Plain or ClaudeStreamJson
    pub isolation: Isolation,         // InPlace (default), ReadOnly, Worktree
}
```

Defaults: `claude` (`claude -p {prompt} --output-format stream-json --verbose
--permission-mode acceptEdits`) and `codex` (`codex exec {prompt}`). The default agent is
`claude`. A user adds agents in `user_config.rs`.

Nobody can answer a permission prompt in a background task. So each spec names the permission
flags up front. lvi never adds flags that widen permissions.

## 5. Architecture

```text
:ai ─▶ commands::ex::agent ─▶ ExRequest::Agent(Start{..}) ─▶ App::start_task
                                                              │ spawn (own process group)
                    reader thread: stdout ──▶ OutputFormat::parse_line
                    reader thread: stderr ──▶ lines                  │ mpsc
                                                                      ▼
            Event::Agent(TaskId, AgentEvent::{Line, Done}) ─▶ App::on_agent_event
                                                              │ appends to Editor.tasks
                                                              ▼
                       ui: statusline segment, task picker, task window
```

New code:

- `config::agents`: `AgentConfig`, `AgentSpec`, `Isolation`, `OutputFormat`, `PromptVia`. Data only.
- `agent` (like `lsp`): `runner` spawns the process and the threads; `format` turns an output line
  into text for the log; `prompt` builds the prompt text from the user prompt and the context.
  It imports `config` and `core`. It never changes the `Editor`.
- `editor::tasks`: `TaskList` and `Task` (id, prompt, agent name, status, log, start and end
  time, isolation). The `Editor` owns it, so `ui` can read it.
- `app::agent`: starts and stops tasks, applies events, and keeps the running handles
  (`AgentRuntime`). It is the only place that changes `Editor.tasks`.
- `commands::ex::agent`: the ex commands. They push `ExRequest::Agent`, because starting a process
  is work for the app.
- `Event::Agent(TaskId, AgentEvent)` in `event.rs`.
- `Spawner`: as for LSP, a function type that starts the process. Tests use a fake that runs a
  scripted agent without a real program.

### Threads and cost

- Each task has one thread for stdout and one for stderr. The thread parses stream-JSON, so the
  main thread only appends text.
- The log of a task has a cap (2 MB). Older lines drop and the log says `[N lines dropped]`.
- The main loop already handles all queued events before one frame, so a fast agent causes one
  frame, not one frame for each line.
- Cancel sends `SIGTERM` to the process group, then `SIGKILL` after 2 seconds. Quit kills the
  running tasks. (A confirmation when a task runs is not built.)

### The task window

`Document.task: Option<TaskId>` marks a read-only Markdown document. `app::agent` rewrites its
text after each event of that task and keeps the cursor and scroll if the user is not at the end.
If the cursor is on the last line, the window follows the output (`tail -f`). The Markdown
highlighting applies.

### Prompt and context

`agent::prompt::build(prompt, context)` returns the text that the agent gets:

```text
{prompt}

Context from the editor lvi:
- File: src/app.rs (line 42, column 5)
- Project root: /Users/x/proj
```

Phase 2 adds the selected lines and the diagnostics of the cursor line.

### InPlace and changes on disk

The agent writes files while the user edits buffers. After a task ends (and on `Focus(true)`),
`app::agent` checks each open file for a change on disk (modification time):

- the buffer has no unsaved edits: reload it, keep the cursor position (cut to the new length);
- the buffer has unsaved edits: do nothing to the text. Set the message `src/a.rs changed on disk
  by task 3; :e! loads it`.

A task never changes a buffer in memory. Only the user's own save or reload does.

## 6. Isolation modes

| Mode | Where the agent runs | After the task |
|---|---|---|
| `InPlace` (default) | the project root | buffers reload as above |
| `ReadOnly` | the project root | no file changes expected; the output is the result. lvi does not enforce this: the spec's flags must (for example `--permission-mode plan`). |
| `Worktree` | `git worktree add` in `<git dir>/lvi/tasks/<id>-<time>` on a new branch `lvi/task-<id>-<time>` | `git diff` against the base shows the change. `:task-apply` applies it with `git apply` (`!`: `--3way`). `:task-discard` removes the worktree and branch. At the end of the session, undecided changes are committed to the branch. |

`Worktree` needs a git repository with at least one commit. Without one, `:ai` for that agent
fails with `E900: no git repository for worktree isolation`.

## 7. Phases

**Phase 1: tasks that run in the background (InPlace and ReadOnly).** Config, `Event::Agent`,
runner, `:ai`, `:tasks`, `:task-open`, `:task-cancel`, the statusline segment, the task window,
reload of changed files, a fake agent for tests, help pages and docs.

**Phase 2: worktrees, diffs and more context.** `Worktree` isolation, `:task-diff` (a diff window
with the diff highlighting), `:task-apply`, `:task-discard`, the range as context, the diagnostics
as context, clean-up of worktrees at quit.

**Phase 3 (not in this spec's work):** the `// AI:` comment trigger, follow-up prompts to the same
session, desktop notifications, task logs that survive a restart.

## 8. Tests

- `agent::format`: stream-JSON lines of Claude Code become log text; bad JSON is shown as plain
  text.
- `agent::prompt`: the prompt with and without context.
- Harness tests with the fake spawner: `:ai` makes a running task; events grow the log; `Done`
  changes the status and the message; `:task-cancel` kills; `max_parallel` queues.
- A real process test: `sh -c 'echo hi; sleep 0.1'` as an agent, through the real runner.
- Disk change: a clean buffer reloads; a modified buffer keeps its text and gets the message.
- Every command has a help page (`tests/help.rs`). The reference docs stay up to date
  (`cargo xtask docs`).

## 9. Risks

| Risk | Answer |
|---|---|
| The agent changes a file that the user edits. | The rule in §5: reload clean buffers, never touch dirty ones. |
| A task runs for hours. | `:tasks` shows the elapsed time; `:task-cancel` kills it. |
| The agent output is large. | The 2 MB cap on each log. |
| A permission prompt blocks the agent. | The spec names the permission flags; stdin is closed, so a prompt fails fast. |
