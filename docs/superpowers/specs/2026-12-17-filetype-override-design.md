# Filetype override: design

Status: waiting for approval. Size: small (about six files).

## Intent

Some files have an extension that does not match their content: `.jsonl`
holds JSON lines, `.yaml.tpl` holds YAML with template strings. The user
wants to set the filetype of an open buffer. Then tree-sitter
highlighting, widen and narrow (`<C-9>`, `<C-0>`) and the syntax text
objects work as if the file had the right extension. The user also wants
a rule in `user_config.rs`, so such files are right when they open.

## Goals

- `:filetype yaml`, `:set filetype=yaml` and `:set ft=yaml` set the
  filetype of the current buffer.
- `:filetype` alone shows the filetype. `:filetype detect` removes the
  override and detects again.
- `user_config.rs` maps a file name suffix to a filetype:
  `cfg.filetypes.add(".yaml.tpl", "yaml")`.
- One place answers "what is the filetype of this buffer?":
  `Document::language()`. Highlighting, widen, the statusline, the sign
  column, the picker preview and the LSP all use it.

## Non-goals

- No persistence. The override ends with the buffer. Another vibi
  process that opens the file detects it again.
- No command-line flag.
- No glob patterns. No new crate.
- No injection of one language into another (YAML with templates is
  highlighted as plain YAML).

## Approaches

- **A. Store the language on the document.** Chosen. One source of
  truth. All callers agree with the buffer.
- B. Override only `doc.syntax`. Rejected: the statusline, the sign
  column and the LSP would still read the extension.
- C. Rewrite the path extension. Rejected: it breaks `:w` and every
  feature that uses the path.

## Design

- `Document` gets a `language: Option<&'static str>` field and a
  `language()` getter. `Document::set_language` already parses the
  grammar; it now also stores the id.
- `Document::open` picks the id in this order: a user rule, then
  `language_for` (extension, file name, shebang).
- `Config` gets `filetypes: Filetypes`, a list of `(suffix, id)`.
  The suffix is matched against the end of the file name. The longest
  matching suffix wins. A user rule wins over the built-in detection.
- `:filetype <id>` checks the id against the known ids, then calls
  `set_language` and reparses. An unknown id is an error that lists the
  known ids. `:filetype` completes the ids.
- `:set ft=<id>`, `:set filetype=<id>`, `:set ft?`: `set.rs` handles
  `ft` and `filetype` before the option table, because they are
  buffer-local and `Options` is global. They call the same function as
  `:filetype`.
- A new ex command `filetype` (abbrev `filet`, alias `ft`) in
  `src/commands/ex/filetype.rs`.
- LSP: when the language changes on a buffer that has a server, send
  `didClose`, then `didOpen` with the new `languageId`. The server
  registry then picks the server of the new language. A new language
  without a server leaves the buffer without one.
- Other callers (`ui/statusline.rs`, `Editor::update_sign_columns`,
  `app/lsp.rs`) read `doc.language()`. The picker preview has no
  document, so it takes the rules from `Config` and calls the same
  detection function.
- Docs in the same commit: `docs/syntax.md`, `docs/configuration.md`,
  `docs/ex.md`, `docs/widen.md` (one line), a walkthrough step, and the
  help pages `help/ex/filetype.md` and the `ft` option page.

## Calls I made (change them if you disagree)

1. Suffix match, longest wins, instead of globs.
2. A user rule beats the built-in detection.
3. The override stays if the buffer is written to a new path. It is
   cleared by `:filetype detect`.
4. `:filetype` is an ex command with alias `ft`. This is not the same as
   Vim's `:filetype on|off`, which vibi does not have.
5. Only ids that have a grammar or appear in `language_for` are valid.

## Left to the builder

- The exact error text and the completion UI.
- Whether `Filetypes` lives in `config/mod.rs` or its own file.
- The test list. Each goal needs a failing test first, as the project
  rules say.
