# :sh: run a command, show its output in a popup

`:sh {cmd}`

Run {cmd} with `$SHELL -c` in the project root of the buffer, and show its
output in a popup. The command runs in the background: you can see the
lines as they come, and vibi does not wait for it. The popup shows stdout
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

Variables in {cmd}. vibi replaces them before the shell runs:

    {filepath}   absolute path of the current file
    {filedir}    the directory of the file
    {filename}   the name of the file, with its extension
    %            the same as {filepath}

    :sh cp {filepath} /tmp/$(basename {filedir})-foobar/{filename}

Each value is quoted for the shell. Do not put quotes around it: a space
in a path is safe. `\%` and `\{` give a literal `%` and `{`. A `{` that
does not start one of the names above stays as it is: `{a,b}` and
`${HOME}` work. In a buffer with no file, `%` is empty and the named
variables give the error E499. The same variables work in `:!` and
`:r !`.

The popup is in the middle of the screen. To put it above the command
line, set `cfg.options.shell_popup = ShellPopup::AboveCmdline` in
`user_config.rs`.

For a command that needs the terminal (an editor, a pager), use `:!`.

See also: |:!| |shell|
