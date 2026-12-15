# vibi — Design Spec

> A terminal editor that **moves like vi** and **feels like Helix**.
> Written in Rust, for macOS only, configured by editing Rust source and recompiling.

Date: 2026-12-11 · Status: draft for review

---

## 1. Vision in one paragraph

`vibi` keeps vi's grammar (`[count][operator][count]motion`, modes, `.`, registers, ex commands with
the usual abbreviations like `:w`, `:vsp`, `:s`, `:!`) and Neovim's window model. From Helix it takes
the parts that need no setup: native LSP, native surround, a which-key popup, native multiple cursors,
syntax-aware widening and narrowing of selections (Alt-o / Alt-i), readable long command names, and a
good-looking UI by default. From neither does it take a config language: your settings live in
`src/config/user_config.rs`, and you recompile.

## 2. What we keep, what we drop

| Source | Keep | Drop |
|---|---|---|
| vi / Neovim | Motions and operators, counts, modes, `.`, macros, marks, registers, ex commands and their abbreviations (`:w`, `:q`, `:wq`, `:x`, `:e`, `:s`, `:g`, `:vsp`, `:sp`, `:!`, `:r !`), `Ctrl-w` window commands, small footprint | Lua, plugin managers, any config DSL, inconsistent UI |
| Helix | Rope text model, changesets/transactions, LSP built in, tree-sitter, surround, which-key, multi-cursor, Alt-o/Alt-i, long readable command names (`:write-quit`, `:buffer-close`), pickers, polished default theme | "Movement is selection" (motions don't pre-select), Helix keybindings that clash with vi (`:vsp`, `x`, `d`, `w` all behave like vi) |

**Rule for conflicts:** if a vi user's muscle memory and Helix disagree on a key, **vi wins**. Helix
features get keys vi doesn't use, or keys borrowed from well-known Neovim plugins (vim-surround,
vim-visual-multi, which-key.nvim, telescope's `<Space>` leader conventions).

## 3. Non-goals

- Linux, Windows, BSD. Only macOS 27+ on Apple Silicon. We may call macOS-only tools (`pbcopy`,
  `pbpaste`, `screencapture`, `qlmanage`, `defaults`) and hardcode the Darwin `termios` layout.
- Runtime config files (TOML/Lua/JSON/YAML). Config is Rust code.
- Plugin system, scripting language, GUI.
- Full Vim regex dialect. We use the `regex` crate's syntax, plus `\<` `\>` translated to `\b`.
- Vimscript compatibility, `:set` of every Vim option (only the options we implement).

## 4. Dependencies (deliberately few)

| Crate | Why we don't write it ourselves | Phase |
|---|---|---|
| `ropey` 1.6 | Rope used by Helix; well tested, O(log n) edits, char-indexed API | 1 |
| `unicode-width` 0.2 | Terminal column width of a char (CJK, emoji) | 1 |
| `unicode-segmentation` 1.x | Grapheme clusters, so `x` deletes "é" (e + accent) and 👍🏽 as one unit | 3 (chars are fine before then) |
| `regex` 1.x | `:s`, `/`, `:g`. Writing a correct regex engine is a project of its own | 2 |
| `tree-sitter` + grammar crates | Syntax highlighting, Alt-o/Alt-i on syntax nodes, `af`/`if` | 3 |

**Hand-written, no crate:** terminal raw mode and escape sequences (FFI to libc; `crossterm` is not
used), input decoding, rendering and diffing, JSON (for LSP), the LSP client (std threads plus
`mpsc`, no `tokio`), the fuzzy matcher, the pty used by tests, the VT parser used by tests, SVG
screenshots, snapshot testing, CLI argument parsing.

Dev-only tools, not crates: `rsvg-convert` (`brew install librsvg`) for SVG to PNG, falling back to
`qlmanage` (built into macOS).

## 5. Architecture

### 5.1 Layers

```mermaid
flowchart TB
  subgraph Process
    main[main.rs<br/>CLI args] --> app[app.rs<br/>event loop]
    input[term::input thread<br/>stdin bytes → KeyEvent] -->|Event::Key| app
    lspthreads[lsp reader threads] -->|Event::Lsp| app
    app --> dispatch[input::pending + keymap<br/>keys → Action]
    dispatch --> cmds[commands::*<br/>normal / insert / ex]
    cmds --> editor[editor::Editor<br/>documents, views, layout, registers, mode]
    editor --> core[core::*<br/>pure text algorithms:<br/>changeset, cursors, motions, textobjects, search, history]
    app --> ui[ui::*<br/>compositor → Surface]
    ui --> backend[term::Backend<br/>Terminal or Test]
  end
  config[config::user_config.rs] --> editor
  config --> dispatch
  config --> ui
```

Dependency rule (checked by review, not by tooling): **arrows only point down.**
`core` imports nothing from the project but `ropey`. `editor` imports `core`. `commands` imports
`editor` and `core`. `ui` reads `editor` but never changes it. Only `app` and `term` touch the real
terminal. Everything except `term::sys` and `testing::pty` is safe Rust.

### 5.2 A keypress, end to end

```mermaid
sequenceDiagram
  participant T as stdin
  participant D as term::Decoder
  participant A as App
  participant P as input::Pending
  participant K as Keymap
  participant C as command fn
  participant E as Editor
  participant U as ui::render
  participant B as Backend
  T->>D: bytes "d","w"
  D->>A: KeyEvent('d'), KeyEvent('w')
  A->>P: push(key)
  P->>K: lookup(mode, keys so far)
  K-->>P: Operator(Delete) … then Motion(WordStart)
  P->>C: run(Context{count, register, operator, motion})
  C->>E: doc.apply(changeset); history.commit; cursors moved
  A->>U: render(&Editor, &mut Surface)
  U->>B: diff(prev, next) → escape sequences
```

### 5.3 Text model (Helix-shaped, vi-flavoured)

- `Rope` holds the text. All positions are **char indices** (`usize`). Lines/columns are derived.
- Every edit is a `ChangeSet`: a list of `Retain(n) | Delete(n) | Insert(String)` covering the whole
  document. It can be applied, inverted (for undo), and used to map old positions to new ones (this
  keeps the other cursors, marks, and LSP positions correct). Multiple cursors produce one changeset.
- The vi cursor is a point, not a selection: `Cursor { pos, anchor: Option<usize>, want_col }`.
  `anchor` is `Some` only in visual modes. This is the main departure from Helix.
- `Cursors { list: Vec<Cursor>, primary: usize }`, always sorted, never overlapping. A single cursor
  is just a list of length 1, so multi-cursor support is there from day one.
- Undo is a tree of **steps** (see `docs/rope.md` §7). A step is a list of `(changeset, inverse)`
  pairs plus cursors before and after. An insert-mode session (from `i` to `Esc`) is one step, as
  in vi. A change after an undo starts a new branch; `g-`, `g+` and `:undo` reach every branch.

### 5.4 The vi grammar engine

`input::Pending` is a small state machine:

```
Idle ──digit──▶ Count ──"──▶ Register ──op──▶ OperatorPending ──motion / textobject──▶ execute
  │                                              │   └─same op key (dd, yy, cc)──▶ linewise execute
  └─────────── simple command (x, p, u, i…) ─────┴────────────────────────────▶ execute
```

Keymaps are **tries** of key sequences per mode (`Normal`, `Insert`, `Visual`, `OperatorPending`,
`Command`). Each leaf is an `Action` with a `name` and a one-line `doc`. The which-key popup is
just "show the children of the current trie node with their docs". Configs bind keys to Rust
functions, so **a typo in your config is a compile error**.

Motions return `MotionResult { pos, kind: Exclusive | Inclusive | Linewise, want_col }`. Operators
turn `(cursor, MotionResult)` into a char range using vi's exclusive/inclusive/linewise rules
(including the `dw` at end of line special case and `cw` acting like `ce`).

### 5.5 Ex commands: vi names and Helix names

Every ex command has a canonical **vi name**, a **minimum abbreviation**, and optional **readable
aliases**:

```rust
ExCommand { name: "vsplit", abbrev: "vs", aliases: &["vertical-split"], doc: "Split window vertically", .. }
```

`:vs`, `:vsp`, `:vspl`, `:vsplit` and `:vertical-split` all match. The rule: the input equals an alias,
or `abbrev` is a prefix of the input and the input is a prefix of `name`. Ranges (`%`, `.`, `$`, `N`,
`'<,'>`, `'a`, `/pat/`, `+N`/`-N`) and `!` (bang) are parsed once in `ex::parser`.

### 5.6 Rendering

`ui` draws into a `Surface`: a grid of `Cell { symbol: String, style: Style }` (`symbol` is a
grapheme; wide graphemes are followed by an empty "continuation" cell). The frame is diffed against
the previous one and only changed cells are written, in one `write` call, inside a synchronized-
update escape (`CSI ? 2026 h/l`) so the screen never tears. Phase 1 renders with one function;
Phase 2 adds a Helix-style `Compositor` (a stack of `Component`s) for popups.

### 5.7 LSP

- `lsp::Registry` starts at most one server per `(language, root)`. Roots come from markers
  (`Cargo.toml`, `package.json`, `go.mod`, `pyproject.toml`, `.git`).
- One reader thread and one writer thread per server process; messages reach `App` as
  `Event::Lsp(server_id, Message)`. No async runtime.
- The server table lives in `user_config.rs`. "Just works" means the defaults list the usual
  servers (rust-analyzer, typescript-language-server, gopls, pyright/basedpyright,
  clangd, lua-language-server, marksman, taplo, json/css/html servers from vscode-langservers) and
  start whichever is on `PATH`. `vibi --health` prints which ones were found, like `hx --health`.
- Position encoding: we ask for `utf-32` (which is char indices), else fall back to `utf-16` with
  conversion in `lsp::position`.

### 5.8 Configuration as code

```rust
// src/config/user_config.rs  — the only file you're meant to edit
pub fn user_config(cfg: &mut Config) {
    cfg.options.relative_number = true;
    cfg.options.scrolloff = 8;
    cfg.theme = themes::tokyonight();
    cfg.keys.normal("<Space>w", cmd::write);            // fn pointer: typo = compile error
    cfg.keys.normal("<C-s>", cmd::write);
    cfg.lsp.server("rust", ["rust-analyzer"]);
}
```

`Config::default()` holds the good defaults; `user_config` only changes them. Rebuild with
`cargo install --path .` (or `cargo xtask install`).

### 5.9 Testing and pictures

There are three layers, and each phase's definition of done includes all three:

1. **Unit and table tests on `core`**, which is pure: `("hel|lo world", "w") → "hello |world"`
   (`|` marks a cursor).
2. **Headless harness.** `Harness` drives a real `App` with a `TestBackend` and no terminal:
   `h.keys("ciwfoo<Esc>")`, then checks text, cursors, mode, messages and the **rendered screen**
   against golden files in `tests/snapshots/*.txt` (refresh them with `UPDATE_SNAPSHOTS=1`). Every
   screen snapshot also writes an SVG.
3. **The real binary in a pty.** `tests/e2e_pty.rs` and `cargo xtask shot` start the compiled `vibi`
   in a pseudo-terminal, type keys, and parse the output with a small VT parser into the same
   `Surface`. From that they can assert on the screen or export **SVG and PNG pictures** of the
   real running editor. `cargo xtask shot --window` also captures actual pixels from a Terminal.app
   window with `screencapture`. `cargo xtask gallery` regenerates `docs/screenshots/` from the
   scripts in `shots/*.keys`.

`vibi --headless --size 100x30 --keys 'ihello<Esc>' --print-screen` prints the final screen as text,
which is handy for quick checks by hand or by an agent.

### 5.10 Understandability rules (enforced in review)

- Every file starts with a `//!` module doc: what it is, who calls it, and a diagram if there's flow.
- Functions do one thing, usually 25 lines or fewer, 40 at most. A longer `match` table is fine.
- No `unwrap()` outside tests and proven invariants; those use `expect("why this can't fail")`.
- `#![warn(missing_docs)]` on the lib; every `pub` item has a doc comment.
- `unsafe` lives only in `term/sys.rs` and `testing/pty.rs`, and every block has a `// SAFETY:` note.
- `cargo clippy -- -D warnings` and `cargo fmt --check` are clean on every commit.
- `docs/` is updated in the same commit as the behavior it describes.
  `docs/reference/ex-commands.md` and `docs/reference/keys.md` are **generated** from the registries
  (`cargo xtask docs`), so they can't go stale; CI-style `cargo xtask check` fails if they differ.
- Decisions are recorded in `docs/adr/NNNN-title.md`.

### 5.11 Writing rules (docs, comments, commits)

- Use **Simplified Technical English (ASD-STE100)**: short sentences, active voice, the imperative for procedures, one term for one meaning (the glossary term), no idioms.
- The reader is an expert developer. Do not explain general Rust, terminals or vi. Explain in depth what is specific to vibi: the rope and changesets (`docs/rope.md`, with SVG diagrams of the tree, lookups and inserts), and the common code paths (`docs/walkthroughs/`):
  - a movement key (`w`): stdin → decoder → pending keys → motion → cursor → render diff → bytes;
  - an edit key (`x`, `ciwfoo<Esc>`): … → changeset → rope → history → redraw;
  - a save (`:w`): cmdline → ex parser → atomic write → rename on disk.
- Walkthroughs name real `file.rs:function` references, and `cargo xtask check` verifies that they exist.
- Diagrams: Mermaid for flows and sequences, and hand-written SVG (readable in light and dark mode) for data structures.
- Commits use Conventional Commits with a body that says what changed and why. Use a subject-only commit only for a very simple change. Commits have no `Co-Authored-By`, agent or session trailers.

## 6. Feature sets per phase

### Phase 1: usable minimal editor
Open/edit/save one file at a time (`vibi file`, `:e`). Normal, Insert, Command-line modes. Motions
`h j k l w b e W B E 0 ^ $ gg G {count}G f F t T ; , %`. Operators `d c y` with motions, `dd cc yy`,
`D C Y`, `x X s r`, `p P`, `J`, `u` / `Ctrl-r`, `.` is **not** yet. Insert entries `i a I A o O`.
Insert keys: text, Enter (keep indentation), Backspace, Tab, arrows, `Ctrl-w`, `Ctrl-u`. Search
`/ ? n N` (literal). Scrolling `Ctrl-d Ctrl-u Ctrl-f Ctrl-b Ctrl-e Ctrl-y zz zt zb`. Ex:
`:w :w {file} :q :q! :wq :x :e {file} :e! :{N}` (+ long names `:write`, `:quit`, `:write-quit`).
UI: line numbers, a plain status line (mode, file, modified flag, line:col), a message/command line,
cursor shape per mode. The headless harness, snapshots, the pty e2e test and `xtask shot` all work.

### Phase 2: the full command set (4 milestones)
- **2A, vi grammar complete:** visual `v V Ctrl-v` (+ `o`, `gv`, `I`/`A` on block), text objects
  (`iw aw iW aW is as ip ap i( a( i[ a[ i{ a{ i< a< i" a" i' a' i\` a\` it at`), `.` repeat,
  registers (`"a`–`"z`, `"A` append, `"0`, `"1`–`"9`, `"-`, `"_`, `"+` via pbcopy/pbpaste, `"/`,
  `":`, `".`), macros `q{r}` / `@{r}` / `@@`, marks `m{a-z}` `'` `` ` `` `''`, `~ g~ gu gU`, `> <` (`>>`),
  `=` (reindent only), `gJ`, `R` replace mode, `*` `#`, `{ }`, `H M L`, `Ctrl-a/Ctrl-x`, `gi`,
  `Ctrl-o`/`Ctrl-i` jumplist, `g;`, insert `Ctrl-r {reg}`, `Ctrl-o`, regex search with incremental
  highlight.
- **2B, ex and windows:** ranges and `:s/pat/rep/[gci]`, `:g/pat/cmd`, `:v`, `:d`, `:m`, `:t`/`:co`,
  `:normal`, `:!cmd`, `:r !cmd`, `:{range}!filter`, `:noh`, `:set` for implemented options, `:sp`
  `:vsp` `:new` `:vnew` `:close` `:only`, `Ctrl-w h j k l w W s v q c o = + - < > _ |`, buffers `:ls`
  `:b N` `:bn` `:bp` `:bd`, `:e#`/`Ctrl-^`, `:wa` `:qa` `:wqa`, `:cd` `:pwd`, history in the
  command line (Up/Down) and Tab completion of commands and paths.
- **2C, the Helix niceties, with vi keys:**
  - Surround: `s{motion}{char}`, `ss`, `S`, `ds{char}`, `cs{old}{new}`, visual `s{char}` and `S{char}`. There is no `ys`.
  - Multiple cursors: `Ctrl-n` adds a cursor at the next match of the word or selection (`Ctrl-n`
    again for more, `Ctrl-x` skips one), `Alt-j`/`Alt-k` add a cursor below/above, `Ctrl-v` + `I`/`A`,
    `:s`-free `gC` "cursor at every match in the selection". Every normal/insert command runs at
    each cursor. `Esc` in normal mode collapses to the primary cursor.
  - Widen/narrow: `Alt-o` expands the selection (enters visual mode) through the text-object ladder
    word → quotes → brackets (innermost to outermost) → paragraph → file; `Alt-i` steps back down.
    Phase 3 swaps in tree-sitter nodes when a grammar is available.
  - Which-key: after a prefix (`g`, `z`, `[`, `]`, `Ctrl-w`, `"`, `<Space>`, operator-pending)
    with no follow-up for `which_key_delay` (default 300 ms), a popup lists the next keys and their docs.
  - `<Space>` leader menu (Helix-like): `f` files, `b` buffers, `s` symbols, `d` diagnostics,
    `/` grep, `r` rename, `a` code action, `k` hover, `w` → `Ctrl-w`, `y`/`p` system clipboard.
    In Phase 2 these map to commands; pickers arrive in Phase 3 (until then they show "not yet").
- **2D, LSP core:** start/stop, `didOpen/didChange/didSave/didClose`, diagnostics (stored, `]d [d`,
  shown as a message and a minimal gutter sign), `gd gD gy gi gr` (goto definition, declaration, type,
  implementation, references; one result jumps, several fill the quickfix list), `K` hover (plain
  popup), `<Space>r` rename, `<Space>a` code actions (numbered list), formatting `:format` /
  `gq` fallback, completion via `Ctrl-x Ctrl-o` and auto-trigger (plain list), `vibi --health`.

### Phase 3: UI that looks good with zero config
Truecolor theme system with two built-in themes (dark and light, following macOS appearance), tree-sitter highlighting
for Rust, TOML, Markdown, JSON, Python, JavaScript/TypeScript/TSX, Go, Bash, C, Lua, HTML, CSS, YAML. Tree-sitter-based Alt-o/Alt-i and
`af/if/ac/ic/aa/ia` text objects. A Compositor with bordered popups. A polished which-key. A statusline with
mode pill, file, git branch, diagnostics counts, LSP status, position and filetype. Fuzzy pickers
(files via `git ls-files` fallback directory walk, buffers, symbols, workspace symbols, diagnostics,
live grep via `rg` if present, ex commands, jumplist) with preview. Completion menu with
docs side panel, signature help, hover with markdown styling. Diagnostics as gutter signs, undercurl
and end-of-line virtual text. Cmdline completion popup (wildmenu) showing each command's doc. Window
separators, inactive window dimming, cursorline, matching-bracket highlight, indent guides,
optional whitespace rendering, `:s` live preview, grapheme-correct cursor movement, and a start screen when opened without a file.

## 7. Success criteria

- Phase 1: you can edit and save a real file with no surprises for the commands listed. There are
  no panics on empty files, CRLF files, wide chars, or a 10x3 terminal. Startup is under 20 ms; the
  release binary is under 2 MB; RSS with a 10 MB file is under 40 MB.
- Phase 2: you can do a day's work in a Rust project (navigate with LSP, rename, splits, `:s`,
  macros, surround, multi-cursor) without opening Neovim.
- Phase 3: side-by-side screenshots with Helix (same file, same size) look at least as clean;
  startup is under 40 ms with tree-sitter and the binary is under 15 MB.
