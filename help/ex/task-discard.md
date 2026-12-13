# :task-discard: delete the worktree of a task

`:task-discard [id]`

Delete the worktree and the branch of the task [id], and with them its
changes. Without [id], use the newest worktree task that waits for
review. Your working tree does not change.

See also: |:task-diff| |:task-apply| |agents|
