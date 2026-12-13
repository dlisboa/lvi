# :task-open: show the log of an agent task

`:task-open [id]`

Show the task [id] in a window. Without [id], show the newest task. The
window is a Markdown view of the prompt, the status and the log. It
grows while the task runs. If the cursor is on the last line, the window
follows the output. Move up to read, and it stays where it is.

The window is a view, not a file: an edit is lost at the next update.
`:q` closes it without a warning.

See also: |:tasks| |:ai| |agents|
