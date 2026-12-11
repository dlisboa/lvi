# Handoff: the state of lvi and how to continue

For the next agent or model. Read this, then `CLAUDE.md` (the rules), then `docs/README.md`.

## Where the work is

- Phase 1 and Phase 2 are done and tagged `v0.2.0`. The help system (`:help`, `help/`) is done.
- Phase 3 (UI) is in progress. The plan is `docs/superpowers/plans/2026-12-11-lvi.md`, section
  "PHASE 3"; each task has checkboxes. Check `git log --oneline` for the latest commits.

| Task | State |
|---|---|
| 3.1 Theme system | done (`f31d266`): see `docs/themes.md` |
| 3.2 Tree-sitter highlighting | done: see `docs/syntax.md`, ADR 0009 |
| 3.3 Syntax-aware widen and text objects | done: `docs/syntax.md` |
| 3.4 Popups, which-key, cmdline completion, polished | done: `docs/rendering.md` |
| 3.5 Statusline, gutter, editor decorations | done: `docs/configuration.md` |
| 3.6 Fuzzy matcher and pickers | done |
| 3.7 Polished LSP UI | done |
| 3.8 Graphemes, live `:s` preview, start screen | done: ADR 0010 |
| 3.9 Phase 3 gate | next |

The owner's feedback that drives Phase 3: the UI must fit the terminal theme, dark or light. Text
uses the terminal's own colors (`Theme::text` is empty); shades come from the terminal background
(OSC 11). Keep this rule in later tasks: do not paint the text background.

## How to work here

- `export PATH="$HOME/.cargo/bin:$PATH"` first.
- **Commit gate.** Commit only after `cargo xtask check` passes (fmt, clippy pedantic with
  `-D warnings`, all tests, generated docs up to date). The pattern used so far:

  ```sh
  LOG=$TMPDIR/lvi-check.log
  if cargo xtask check > $LOG 2>&1; then git add -A && git commit -q -F - <<'MSG'
  type(scope): subject
  
  Body in STE, wrapped at 72. What and why. No trailers.
  MSG
  else grep -E '^(error)|-->|panicked|FAILED|not up to date' $LOG | head; fi
  ```

- Run `cargo xtask docs` before the check when ex commands, keys or options change (it
  regenerates `docs/reference/`).
- Tick the plan checkboxes of a task in the same commit as the task.
- Every new command, key, ex command, option or CLI flag needs a page in `help/`
  (`docs/help.md`); `tests/help.rs` fails without one. Lines at most 76 chars.
- Docs, comments and commit messages are in Simplified Technical English (`docs/style.md`). No
  `Co-Authored-By` or agent trailers.
- A new crate needs an ADR in `docs/adr/` and the owner's approval. Spec §4 already approves
  `tree-sitter` and grammar crates for Phase 3 and `unicode-segmentation` for graphemes; still
  write the ADR (the next number is 0010; 0009 is tree-sitter).
- Functions: 40 lines at most, except `match` tables. `cargo xtask check` prints a warning for each
  longer function; only tables are allowed to stay.
- Screenshots: `cargo xtask shot shots/<name>.keys` drives the release binary in a pty. The header
  is `# size WxH file=PATH bg=RRGGBB`. `cargo xtask gallery` runs all scripts into
  `docs/screenshots/`. Look at the PNGs for UI tasks.

## Traps that cost time before

- Python or sed edits after `cargo fmt`: rustfmt reflows code, so an exact-text replace can miss.
  Check that an edit applied (`grep`), or use the Edit tool on the current text.
- In harness key notation, `<` starts a key name. Type a literal `<` as `<lt>`
  (`h.keys(":h <lt>c-w>s<CR>")`).
- `tests/help.rs` link check: `|tag|` is a link, except in Markdown table rows. Write the key `|`
  as `<bar>` in help text.
- Clippy pedantic is strict: `#[must_use]` on builders, no `map().unwrap_or_default()`, no
  single-char bindings in bulk, `assert_eq!(x.len(), 0)` instead of `assert!(x.is_empty())` in
  some tests.
- The real-terminal start-up (`app::run_in_terminal`) queries the terminal (OSC 11). The test VT
  (`testing/vt.rs`) does not answer; lvi then waits up to 150 ms.
- `tests/lsp_real.rs` is ignored; run it with `-- --ignored` when rust-analyzer is installed.

## Next steps for Task 3.4 (popups, polished)

Read Task 3.4 in the plan. Keep the theme rule: popups use `theme.popup*` shades; do not paint the
text background. The which-key popup covers the right side of the status line (see
`docs/screenshots/p3-theme-dark.png`); place it above the status line or shrink it. Look at the
pictures after each change (`cargo xtask shot shots/p3-theme-dark.keys`, and the light one).

Keep an eye on the binary size (now 10.0 MB; limit 15 MB) and the start-up time (19.6 ms; limit
40 ms): `cargo xtask bench`. Run `cargo xtask gallery` and look at the pictures for UI tasks.
