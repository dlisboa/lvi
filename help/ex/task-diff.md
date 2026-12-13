# :task-diff: show the diff of a worktree task

`:task-diff [id]`

Show the changes of the task [id] in a window. Without [id], use the
newest worktree task that you have not applied or discarded. Added lines
are green, removed lines red, and the `@@` lines of the hunks blue.

The diff is ready when the task has ended. Before that, the window says
so, and it fills in when the diff arrives.

Only a task whose agent has `Isolation::Worktree` has a diff.

See also: |:task-apply| |:task-discard| |:task-open| |agents|
