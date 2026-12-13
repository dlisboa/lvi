---
tags: :agent
---
# :ai: start a background agent task

`:ai [@agent] {prompt}`

Start an agent in the background and go on editing. The agent gets
{prompt}, and the file, the cursor line and the project root of the
current buffer. Without `@agent`, `:ai` uses the default agent
(`cfg.agents.default`, `claude` at first). `:ai @codex explain this`
uses the agent `codex`.

The task runs in the project root. Its isolation decides what it may do:
`InPlace` (the default) lets the agent change the files. When the task
ends, lvi reloads each buffer without unsaved edits whose file changed on
disk. A buffer with unsaved edits keeps its text, and a message tells you
(once for each change). `:e!` loads the file. The terminal focus event
does the same check while a task exists.

At most `max_parallel` tasks run at the same time. The others wait.
When a task ends, the message line says so.

See also: |:tasks| |:task-open| |:task-cancel| |:task-diff| |agents|
