# ADR 0008: Help pages are files, packed into the binary with a hand-written LZSS

## Context

`:help` must explain every command. The text must be easy to read and to write, so it does not go
into Rust string literals. vibi is one binary: it must not depend on files next to it at run time.

Compression keeps the binary small. A crate such as `miniz_oxide` would do it, but spec §4 allows
no new crate without an ADR and the owner's approval, and lists compression nowhere.

## Decision

- The pages are Markdown files in `help/`, one per command, key action, ex command, option and
  topic. A file's path names what it explains; tags from the keymaps, `EX_COMMANDS` and
  `OPTION_SPECS` point to it (see [help.md](../help.md)).
- `build.rs` packs them into one archive and compresses it. The library includes the archive with
  `include_bytes!` and decompresses it on the first `:help`.
- The compressor is a small hand-written LZSS (`src/help/lz.rs`, about 150 lines): 64 KiB window,
  matches of 3 to 258 bytes, hash chains. `build.rs` and the library include the same file.

## Consequences

- No new dependency. The ratio is about 2:1 (72 KB of pages, 33 KB packed). A DEFLATE crate
  would compress better; the difference is a few KB.
- The release binary grew from 1.93 MB to 2.00 MB with the help, the lookup and the
  decompressor.
- `build.rs` runs on every change under `help/`. It is fast (well under a second).
- A test checks that every command has a page, so a new command without help fails CI.
