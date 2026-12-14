# The help

`:help {tag}` shows a page (|:help|). The pages are Markdown files in the
directory `help/` of the vibi repository, packed into the binary when vibi
is built.

## Write a page

One file for each command, key action, option and topic:

| File | For |
|---|---|
| `ex/bdelete.md` | `:bdelete`; `:!` is `ex/bang.md` |
| `commands/delete_char.md` | the command `delete_char` (its code name) |
| `motions/word-start.md` | the motion `WordStart`: `w` and `W` |
| `operators/delete.md` | the operator `d` |
| `objects/word.md` | the text objects `iw` `aw` `iW` `aW` |
| `options/tabstop.md` | `'tabstop'` |
| `topics/lsp.md` | the topic `lsp` |

A page starts with a `# ` title. The tags of a page come from its keys,
its ex command or option, and its topic name; add more in front matter:

    ---
    tags: dd
    ---
    # d: delete

Under the title, `:help` adds the forms of an ex command and the keys that
run the page's action, from the current key bindings.

Write a tag between two bars for a link, as in |:bdelete|; `<C-]>`
follows it. Write the key `<bar>` for a
vertical line in the text, because a bar starts a link. The tests check
that every command, key, option and flag has a page, and that each link
works.
