# :task-cancel: stop an agent task

`:task-cancel [id]`

Stop the task [id]. Without [id], stop the newest task that is not over.
lvi sends SIGTERM to the process group of the agent, and SIGKILL two
seconds later if it is still there. A queued task does not start.

Changes that the agent already wrote stay on disk.

See also: |:ai| |:tasks| |agents|
