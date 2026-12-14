# Handoff: the state of vibi and how to continue

For the next agent or model. Read this, then `CLAUDE.md` (the rules), then `docs/README.md`.

## Where the work is

- Phase 1, Phase 2 (`v0.2.0`), the help system (`:help`), and Phase 3 (`v0.3.0`) are done.
- The plan is `docs/superpowers/plans/2026-12-11-vibi.md` (see "After Phase 3" for backlog items).

| Task | State |
|---|---|
| 3.1 Theme system | done (`f31d266`): see `docs/themes.md` |
| 3.2 Tree-sitter highlighting | done (`44381fe`): see `docs/syntax.md`, ADR 0009 |
| 3.3 Syntax-aware widen and text objects | done (`39dd4ad`): `docs/syntax.md` |
| 3.4 Popups, which-key, cmdline completion, polished | done (`9232db2`): `docs/rendering.md` |
| 3.5 Statusline, gutter, editor decorations | done (`69408c6`): `docs/configuration.md` |
| 3.6 Fuzzy matcher and pickers | done (`6401ca6`) |
| 3.7 Polished LSP UI | done (`6d4a799`) |
| 3.8 Graphemes, live `:s` preview, start screen | done (`845de20`): ADR 0010 |
| 3.9 Phase 3 gate (`v0.3.0`) | done: `docs/screenshots/compare/`, `docs/benchmarks.md` |

The owner's feedback that drives Phase 3: the UI must fit the terminal theme, dark or light. Text
uses the terminal's own colors (`Theme::text` is empty); shades come from the terminal background
(OSC 11). Keep this rule in later tasks: do not paint the text background.

## How to work here

- `export PATH="$HOME/.cargo/bin:$PATH"` first.
- **Commit gate.** Commit only after `cargo xtask check` passes (fmt, clippy pedantic with
  `-D warnings`, all tests, generated docs up to date). The pattern used so far:

  ```sh
  LOG=$TMPDIR/vibi-check.log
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
  (`testing/vt.rs`) does not answer; vibi then waits up to 150 ms.
- `tests/lsp_real.rs` is ignored; run it with `-- --ignored` when rust-analyzer and ruby-lsp
  are installed.

## Current status (Phase 3 complete, `v0.3.0`)

Phase 3 is complete and tagged `v0.3.0`. Keep the theme rule in future UI work: `Theme::text` stays
empty and shades derive from the terminal background. Binary size is 10.19 MB (limit 15 MB),
start-up is 20.4 ms (limit 40 ms), and peak RSS on a 10 MB file is 35.0 MB (limit 40 MB). See
"After Phase 3" in `docs/superpowers/plans/2026-12-11-vibi.md` and `docs/known-issues.md` for
backlog items.
