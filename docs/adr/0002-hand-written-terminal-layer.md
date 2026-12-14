# ADR 0002: Write the terminal layer by hand

Status: accepted · 2026-12-11

## Context

Most Rust editors use `crossterm` or `termion`. Those crates support many platforms and many
terminals. vibi supports only macOS, and it uses only a small set of escape sequences.

## Decision

Write the terminal layer in `src/term/`. Call `tcgetattr`, `tcsetattr`, `ioctl`, `poll` and
`signal` through `unsafe extern "C"`, with the Darwin `termios` layout. Decode the input bytes and
write the escape sequences ourselves. Put all `unsafe` code in `src/term/sys.rs`.

## Consequences

- There are no dependencies for the terminal, and the code is small.
- `docs/terminal.md` lists each escape sequence that vibi writes and reads. The VT parser in the
  tests accepts only those sequences. If vibi writes an undocumented sequence, a test fails.
- Support for other platforms needs new code. This is not a goal.
