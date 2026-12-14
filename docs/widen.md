# Widen, narrow and the `<Space>` leader

## Widen and narrow

Code: `src/core/widen.rs` (the ladder), `src/commands/widen.rs` (the commands),
`View::widen` in `src/editor/view.rs` (the stacks).

| Key | Mode | Action |
|---|---|---|
| `<C-9>` | normal, visual | Select the next larger text object at each cursor. Enter charwise visual mode. |
| `<C-0>` | visual | Go back to the range before the last `<C-9>`. Below the first step, leave visual mode. |

### The ladder

`TextObjectLadder::expand(text, range)` collects these objects at the start of the range, inner and
around: word, the three quotes, the four bracket pairs and tags at each nesting depth, paragraph,
and the whole file. It picks the smallest one that **strictly contains** the range. An object
that is equal to the range is skipped, so `i(` is skipped when `a"` already covers the same text.

```
f("a|bc d")      start: the empty range at the cursor
    abc          iw
    abc␠         aw
    abc d        i"
   "abc d"       a"
  ("abc d")      a(
f("abc d")       ip, then the whole file
```

A multi-line block uses the linewise inner range, as `i{` does: `{\n    ab\n}` gives `    ab\n`
first, then the whole block.

`SelectionLadder` is a trait. A buffer with a syntax tree uses `syntax::objects::SyntaxLadder`
instead: the next larger node of the tree ([syntax.md](syntax.md)).

### The stacks

The plan put a `widen_stack` in each `Cursor`. `Cursor` is `Copy`, and many commands copy it, so
the stacks are in the view instead: `View::widen` holds one stack per cursor and the history
revision of the document.

- `<C-9>` finds the stack whose top is the cursor's selection, or starts one, and pushes the next
  range.
- `<C-0>` finds the same stack and pops it.
- A cursor that moved does not match its stack any more. An edit changes the revision, and the next
  `<C-9>` or `<C-0>` drops all stacks.

## The `<Space>` leader

Code: `src/commands/leader.rs`, `bind_leader` in `src/input/default_keys.rs`.

`<Space>` is a group in normal and visual mode. In operator-pending mode it is still the motion
`l`, so `d<Space>` works.

| Keys | Action |
|---|---|
| `<Space>w…` | The `<C-w>` window commands: `<Space>wv` splits. |
| `<Space>y` | Yank the line (normal) or the selection (visual) to the clipboard, register `+`. |
| `<Space>p` | Paste from the clipboard after the cursor, or over the selection. |
| `<Space>/`, `<Space>g` | Live grep: search the project root in a picker (`:grep`). |
| `<Space>f b s d` | Pickers: files, buffers, symbols, diagnostics. Phase 3. Now they show "not yet". |
| `<Space>r a k` | Rename, code action, hover. Milestone 2D binds them. |

### The project root

Code: `src/editor/root.rs` (the rules), `Editor::root` and `Editor::set_root_from` in
`src/editor/mod.rs`, `handle_picker_request` in `src/app/pickers.rs`.

The file picker (`<Space>f`, `:find-file`), the live grep (`<Space>/`, `<Space>g`, `:grep`) and the
workspace symbol scan search the **project root**, not the working directory. `git ls-files` and
`rg` run in the root, so the list shows paths relative to the root.

At startup, `main` calls `set_root_from` once with the file argument. `project_root` walks up from
the directory of the file (or from the working directory, if there is no file) and stops at the
first directory that matches one of these rules:

1. The directory holds `.git`. A `.git` directory and a `.git` file (a worktree) both match.
2. The parent of the directory has the name `.config`. `~/.config/nvim/lua/x/init.lua` gives
   `~/.config/nvim`.

The nearest match wins. If no directory matches, the root is the working directory. The walk
removes `.` and `..` lexically and does not resolve symlinks.

The root does not change when lvi opens another file (`:e`, `gd`, a picker). `:cd {dir}` changes
the working directory and sets the root to it.

This root is not the root of a language server. The LSP client finds its own root for each file
from the markers of the server spec (see [lsp.md](lsp.md)).
