# The help system

`:help` shows pages from the directory `help/`. This page explains how the pages get into the
binary, how a tag finds its page, and how to write a page. The page `:help help` has the short
version for users.

Code: `build.rs`, `src/help/` (the packed files), `src/commands/help.rs` (tags, lookup, the help
window), `src/commands/ex/help.rs` (`:help`), `tests/help.rs` (coverage).

## From files to the binary

```mermaid
flowchart LR
  files["help/**/*.md"] --> build["build.rs<br/>pack in path order"]
  build --> lz["help::lz::compress"]
  lz --> out["OUT_DIR/help.lz"]
  out -->|include_bytes!| archive["help::ARCHIVE"]
  archive -->|first use: decompress, parse| files2["help::files()"]
```

- `build.rs` reads every `.md` file under `help/`, in path order, and writes one archive: for each
  file `u32 LE path length, path, u32 LE text length, text`. It compresses the archive with
  `src/help/lz.rs` and writes `OUT_DIR/help.lz`. `cargo:rerun-if-changed=help` rebuilds it when a
  file changes.
- `src/help/mod.rs` includes the archive with `include_bytes!`. On the first `:help` (a
  `LazyLock`), it decompresses it and parses each file into a `HelpFile`: path, front matter tags,
  title, body.
- `build.rs` and the library include the same `lz.rs`, so the format has one definition. It is a
  hand-written LZSS (ADR [0008](adr/0008-help-files-packed-with-lzss.md)): the 263 pages (72 KB
  of text) become a 33 KB archive.

## Tags

`help::files()` knows paths, not commands. `commands::help::tags` gives each file its tags:

| Source | Tags | File |
|---|---|---|
| front matter | as written: `tags: dd` | that file |
| a topic | the file stem: `lsp` | `topics/lsp.md` |
| `EX_COMMANDS` | `:bdelete`, `:bd`, each alias | `ex_path(name)`: `ex/bdelete.md`, `ex/bang.md` for `:!` |
| `OPTION_SPECS` | `'tabstop'`, `'ts'` | `options/tabstop.md` |
| each binding of each keymap | the keys, with a mode prefix | `action_path(action)` |

`action_path` names the file by what the key runs: `Action::Command(c)` is
`commands/{c.name}.md`; a motion, operator or text object is its variant in kebab case
(`Motion::WordStart` → `motions/word-start.md`). The mode prefixes are `v_` (visual), `i_` (insert)
and `o_` (operator-pending); normal mode has none.

Because the key tags come from the live keymaps, a key that `user_config.rs` binds gets the help
of its command, and the "Keys:" line of a page shows the current bindings.

### Lookup

`lookup(tags, query)` returns the first hit of:

1. the exact tags: the query, its canonical key notation (`<c-w>s` → `<C-w>s`), `:query`,
   `'query'`, and the query with each mode prefix;
2. a case-insensitive exact match;
3. the shortest tag that starts with the query or with `:query`.

So `:help bd` finds `:bd`, `:help S` finds `v_S`, and `:help bdel` finds `:bdelete`.

### The page as shown

`render` inserts two generated lines under the title: `Command: :bd[elete]  :buffer-close` for an
ex command, and `Keys: …` with the bindings that are not in the file's name or front matter.

## The help window

`show` puts the page in a help document (`Document::help` holds its title):

- A help document is never modified, so `:q` closes the window without `E37`. It is not
  modifiable (`Document::modifiable`): each command that changes the text fails with
  `Buffer is not modifiable`, and no command enters insert mode.
- If a window shows a help document, the new page replaces it there. Else a split opens above.
- `Editor::new_help_doc` drops the help documents that no window shows.
- `<C-]>` (`follow_help_tag`) takes the text between the two bars around the cursor, or the word
  under the cursor. A Markdown table row (a line that starts and ends with `|`) has no links.
- `:h <Tab>` completes tags, with or without the `:` or quote.

## Write a page

Pages are Markdown for a reader in a terminal. Write them in STE ([style.md](style.md)), as the
rest of the docs.

```text
---
tags: dd
---
# d: delete

`["x]d{motion}`, `["x][count]dd`

Delete the text that {motion} moves over ...

See also: |D| |x| |operators|
```

- Put the file at the path of what it explains (the table in `:help help`). One file per command,
  key action, ex command, option and topic.
- Start with a `# ` title: the window's status line shows it.
- Keep lines at 76 chars or fewer: the window has a gutter, and vibi does not wrap lines.
- `|tag|` is a link. Write the key `<bar>` for a literal vertical line outside a table.
- Do not list the keys or the ex forms: `render` adds them.

`tests/help.rs` fails when a command, ex command, option, key binding or flag of `vibi` has no page,
when a link does not resolve, when a page has no title, or when a line is too long. Its message
lists each missing file with the keys and docs that need it.
