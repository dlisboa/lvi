# :sh: run a command, show its output in a popup

`:sh {cmd}`

Run {cmd} with `$SHELL -c` in the project root of the buffer, and show its
output in a popup. The command runs in the background: you can see the
lines as they come, and lvi does not wait for it. The popup shows stdout
and stderr in the order the command wrote them. The title shows `running`,
then `exit {code}`, and the command.

    :sh go test ./...

The popup follows the end of the output. Scroll up and it stays where it
is. The popup takes all keys until you close it:

    j k <Down> <Up>     scroll one line
    <C-d> <C-u>         scroll half a page
    g G                 go to the start / the end
    <Esc> q <CR> <C-c>  close, and stop the command

A command that writes more than 10000 lines is stopped. A second `:sh`
replaces the popup and stops the first command.

In {cmd}, `%` is the path of the current file (quoted, absolute) and `\%`
is a literal `%`.

The popup is in the middle of the screen. To put it above the command
line, set `cfg.options.shell_popup = ShellPopup::AboveCmdline` in
`user_config.rs`.

For a command that needs the terminal (an editor, a pager), use `:!`.

See also: |:!| |shell|
