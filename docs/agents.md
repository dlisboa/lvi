# Agent tasks

Code: `src/agent/` (`runner`, `format`, `prompt`, `worktree`), `src/config/agents.rs`, `src/editor/tasks.rs`,
`src/editor/task_windows.rs`, `src/editor/disk.rs`, `src/app/agent.rs`,
`src/app/agent_worktree.rs`, `src/commands/ex/agent.rs`. Design: `docs/superpowers/specs/2026-12-13-agent-tasks.md`. Decision:
ADR [0013](adr/0013-agent-tasks.md).

`:ai {prompt}` starts a coding agent in the background. The editor never waits for it.

```mermaid
flowchart LR
  ai[":ai prompt"] --> req["ExRequest::Agent"]
  req --> app["app::agent<br/>queue, max_parallel"]
  app --> run["agent::runner<br/>3 threads"]
  run -->|"Event::Agent"| loop["main loop"]
  loop --> list["Editor.tasks"]
  list --> ui["status line<br/>picker<br/>task window"]
```

## Threads

Like the LSP client, the worker threads only send events. They hold no editor state.

| Thread | Job |
|---|---|
| stdout | Read lines, run `format::log_lines`, send `AgentEvent::Lines`. |
| stderr | Read lines, send them as they are. |
| wait | Join the two readers, then `wait()` for the exit status, then send `AgentEvent::Done`. |

Because the wait thread joins the readers first, every `Lines` event comes before `Done`. The main
thread only appends text to the log of a task. The log has a cap of 2 MB (`tasks::LOG_CAP`): the
oldest lines go, and the log says how many.

The process runs in its own process group with stdin closed (or the prompt on stdin, `PromptVia::
Stdin`). A permission question of the agent fails at once, because nobody can answer it. Give the
agent its permission flags in the command. `cancel` sends `SIGTERM` to the group (`/bin/kill`, so
there is no new `unsafe`), and `SIGKILL` after two seconds if the process is still there.

## The life of a task

```text
Queued ──pump_tasks (fewer than max_parallel run)──▶ Running ──exit 0──▶ Done
   │                                                    ├──exit ≠ 0 or the program is gone──▶ Failed(why)
   └────────────────── :task-cancel ───────────────────┴──▶ Cancelled
```

A cancelled task stays `Cancelled`: the exit of the killed process arrives after the cancel, and
`finish_task` does not change the status. It does start the next queued task, and it reloads the
files that the task wrote.

## What the agent gets

`agent::prompt::build` puts the context under the prompt:

```text
fix the bug

Context from the editor lvi:
- File: src/app.rs (line 42, column 5)
- Project root: /Users/x/proj
```

With a range (`:2,5ai`, `:%ai`, visual mode), the context also has the text of the lines, cut at a
line end after 20 KB (`prompt::cap_selection`):

```text
- Selected lines 2-5:
```
...the lines...
```
- Diagnostics:
  - line 3: error: expected expression (rustc E0423)
```

The diagnostics are those of the range, or of the cursor line without a range (at most 20).

The project root is the nearest directory above the file with a `.git`. A file outside any
repository has its own directory as root, and a buffer without a path has the current directory.
The agent runs there. A `Worktree` task runs in its worktree, and the prompt names it as the root.

## Configuration

`cfg.agents` (`config::agents::AgentConfig`):

```rust
use lvi::config::agents::{AgentSpec, Isolation, OutputFormat, PromptVia};

cfg.agents.agents.push(AgentSpec {
    name: "aider".into(),
    command: ["aider", "--message", "{prompt}", "--yes"].map(String::from).to_vec(),
    prompt_via: PromptVia::Arg,        // or Stdin
    output: OutputFormat::Plain,       // or ClaudeStreamJson
    isolation: Isolation::InPlace,     // or ReadOnly, or Worktree
});
cfg.agents.default = "aider".into();
cfg.agents.max_parallel = 2;
```

| Field | Meaning |
|---|---|
| `command` | The program and its arguments. With `PromptVia::Arg`, a word that is exactly `{prompt}` becomes the prompt. |
| `output` | `Plain`: each line is a log line. `ClaudeStreamJson`: read `claude --output-format stream-json` (text, one line for each tool, the result). |
| `isolation` | `InPlace` (the default): the agent edits the working tree. `ReadOnly`: for questions. lvi does not enforce it; the flags in `command` must. `Worktree`: see below. |
| `max_parallel` | At most this many tasks run. The others wait. |

## Worktree isolation

An agent with `Isolation::Worktree` works in its own `git worktree`. Your files do not change until
you decide.

```text
:ai ─▶ Queued ─▶ Preparing ─▶ Running ─▶ Done ─▶ (a thread finds the changes) ─▶ review
          pump_tasks   thread: worktree::create     │                        :task-diff
                                                    │                        :task-apply[!]  ─▶ Applied
                                                    │                        :task-discard   ─▶ Discarded
```

| Step | What happens |
|---|---|
| create | `git worktree add -b lvi/task-<id>-<time> <git dir>/lvi/tasks/<id>-<time> HEAD` on a thread. The worktree has the commit `HEAD`, **not** your uncommitted changes. Without a repository or a commit the task fails with `E900`. |
| run | The agent runs in the worktree. The prompt names it as the project root. |
| changes | When the process ends, a thread runs `git add -A` and `git diff --cached <base>` in the worktree. The task window lists the files (`Changes: 2 files: M a.rs, A b.rs`), the picker shows `[2 files]`. |
| `:task-diff` | A window with the diff. Added lines, removed lines and hunk headers have the diff colors of the theme. |
| `:task-apply` | `git diff --cached --binary <base>` goes to `git apply` in the main tree. Nothing is staged. If you changed lines near the agent's, it fails with `E908` and changes nothing. `:task-apply!` uses `--3way`: it merges, needs files without unstaged edits, stages them, and can leave conflict markers. Then the worktree and the branch go, and the buffers reload. |
| `:task-discard` | The worktree and the branch go. |

Cancelling a task while its worktree is made removes the worktree when it arrives, and no process
runs. At the end of the session, `stop_all_tasks` stops the processes. A worktree that nobody decided
has its changes committed to its branch (`git diff <base>...<branch>`), the directory goes, and lvi
prints the branch name when the terminal is back. A worktree without changes goes with its branch.

## Files that change on disk

An `InPlace` agent writes files while you edit buffers. `Editor::reload_changed_files` runs when a
task ends and when the terminal gets the focus (if any task exists):

| Buffer | Result |
|---|---|
| no unsaved edits, file newer than the last read | reload it, keep the cursor position |
| unsaved edits, file newer | keep the text; one warning for each change (`Document::disk_notice`); `:e!` loads the file |
| file the same, or gone | nothing |

A running task never changes a buffer in memory.

## The task window

`:task-open` makes a document with `Document::task = Some(id)`. It is Markdown, so the highlighting
of `docs/syntax.md` applies. `Task::rev` grows on each change, and `Editor::sync_task_docs` writes
the text again once for each frame (not once for each line). A view whose cursor is on the last
line follows the output.

## Tests

`testing::fake_agent::FakeAgent` is a scripted agent on pipes: `say`, `finish`, `launches`,
`was_cancelled`. `Harness::with_agents` connects it. `tests/agent_runner.rs` also runs real
processes (`sh`, `echo`, `cat`).
