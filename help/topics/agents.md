# agents: background AI tasks

`:ai {prompt}` starts a coding agent (Claude Code, Codex or any program)
in the background. You go on editing. The editor never waits for it.

    :[range]ai {prompt}   start a task (|:ai|)
    :ai @codex {prompt}   start a task with the agent `codex`
    :tasks   <Space>t     pick a task (|:tasks|)
    :task-open [id]       show the log of a task (|:task-open|)
    :task-cancel [id]     stop a task (|:task-cancel|)
    :task-diff [id]       show the diff of a worktree task (|:task-diff|)
    :task-apply[!] [id]   apply a worktree task (|:task-apply|)
    :task-discard [id]    delete a worktree task (|:task-discard|)

The status line shows `⟳2 ✓1 ✗1`: tasks that run, are done, failed.

## Agents

The agents are in your config (`cfg.agents`, see |config|). An agent is a
command with the word `{prompt}`: lvi puts the prompt there, or sends it
on stdin. The defaults are `claude` and `codex`.

Nobody can answer a permission question of a background task. Give the
agent the permission flags in its command.

## Isolation

`InPlace`   the agent changes your files (the default)
`ReadOnly`  the agent should only answer; its flags must enforce it
`Worktree`  the agent works in its own `git worktree`, on a new branch
            from `HEAD`. Your files do not change. When it ends, read
            the diff (|:task-diff|), then |:task-apply| or
            |:task-discard| it. It needs a git repository with a commit.
            The worktree does not have your uncommitted changes.

## Changes on disk

When a task ends, lvi checks each open file. A buffer without unsaved
edits reloads, and the cursor stays at its place (cut to the new
length). A buffer with unsaved edits keeps its text, and lvi tells you
which file changed. `:e!` loads the file. The same check runs when the
terminal gets the focus, if any task exists. A running task never
changes a buffer in memory.
