---
tags: lvi -O -o --version --keytest --health --headless --startuptime
tags: --size --keys --print-screen --print-text
---
# The lvi command

    lvi [FILE ...]

Edit each FILE. Each file opens as a buffer (|buffers|), in the order
given, and the window shows the first one. A file that does not exist
opens as a new buffer. If a file cannot be read, the error shows, but
the other files open. The files are the argument list (|:args|).

    lvi -O FILE ...
    lvi -o FILE ...

Open one window for each FILE: `-O` puts the windows side by side, left
to right; `-o` puts them one above the other, top to bottom. The windows
have equal sizes, and the first window has the focus. With one FILE,
`-O` and `-o` do nothing more than `lvi FILE`.

    lvi --version

Print the version.

    lvi --health

List the language servers: whether each program is on `PATH`, its
languages, and the project root for the current directory (|lsp|).

    lvi --keytest

Print each key that lvi decodes, until `q`. Use it to check what your
terminal sends for a key.

    lvi --headless [--size WxH] [--keys KEYS] [--print-screen]
                   [--print-text] [-O | -o] [FILE ...]

Run without a terminal, for scripts and tests: send KEYS (in key notation,
|notation|) to a screen of WxH cells (default 80x24), then print the
screen, the text of the buffer, or both. The exit status is 1 if the last
message is an error.

Example: `lvi --headless --keys 'ddp:wq<CR>' notes.txt` swaps two lines.

    lvi --startuptime FILE [FILE ...]

Write a log of the startup to FILE. Each line has the time since lvi
started, the time since the line before, and what finished: the config,
the file read, each syntax grammar, the terminal steps, the language
server, and `ready`. The header gives the load time: from the start to
the first frame with the file and its syntax colors, when lvi takes keys.
lvi writes FILE at that frame and again at exit, so the second version
also has the later steps. The flag works with any other mode, in any
position.

    # loaded: 29.5 ms (first frame drawn with the file and its ...
        0.000     0.000  lvi starts
       27.342    26.365  syntax: rust grammar and queries loaded

## Environment

    LVI_BACKGROUND=1e1e2e

The terminal background, for a terminal that cannot tell lvi (tmux
without passthrough). lvi then picks the dark or light theme from it.

    COLORTERM=truecolor

The terminal shows 24-bit color. Without it, lvi uses the 256 colors.
