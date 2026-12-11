---
tags: lvi --version --keytest --health --headless
tags: --size --keys --print-screen --print-text
---
# The lvi command

    lvi [FILE]

Edit FILE. A file that does not exist opens as a new buffer.

    lvi --version

Print the version.

    lvi --health

List the language servers: whether each program is on `PATH`, its
languages, and the project root for the current directory (|lsp|).

    lvi --keytest

Print each key that lvi decodes, until `q`. Use it to check what your
terminal sends for a key.

    lvi --headless [--size WxH] [--keys KEYS] [--print-screen]
                   [--print-text] [FILE]

Run without a terminal, for scripts and tests: send KEYS (in key notation,
|notation|) to a screen of WxH cells (default 80x24), then print the
screen, the text of the buffer, or both. The exit status is 1 if the last
message is an error.

Example: `lvi --headless --keys 'ddp:wq<CR>' notes.txt` swaps two lines.

## Environment

    LVI_BACKGROUND=1e1e2e

The terminal background, for a terminal that cannot tell lvi (tmux
without passthrough). lvi then picks the dark or light theme from it.

    COLORTERM=truecolor

The terminal shows 24-bit color. Without it, lvi uses the 256 colors.
