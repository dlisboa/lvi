# :task-apply: apply the changes of a worktree task

`:task-apply[!] [id]`

Apply the changes of the task [id] to your working tree. Without [id],
use the newest worktree task that waits for review. Then delete its
worktree and branch, and reload the buffers whose files changed.

The patch must fit your files as they are. If you changed lines near the
agent's changes, `:task-apply` fails with E908 and changes nothing. Use
`:task-apply!` to merge with `git apply --3way`. That needs files without
unstaged changes. It stages the files, and it can leave conflict
markers.

Errors: E910 the task still runs, E911 no task waits for review, E912
the task has no worktree, E913 the task is applied or discarded.

See also: |:task-diff| |:task-discard| |agents|
