# agents: background AI tasks

`:ai {prompt}` starts a coding agent (Claude Code, Codex or any program)
in the background. You go on editing. The editor never waits for it.

    :ai {prompt}          start a task (|:ai|)
    :ai @codex {prompt}   start a task with the agent `codex`
    :tasks   <Space>t     pick a task (|:tasks|)
    :task-open [id]       show the log of a task (|:task-open|)
    :task-cancel [id]     stop a task (|:task-cancel|)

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
