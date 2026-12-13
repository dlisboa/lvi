# ADR 0012: the Fish and Dockerfile grammars

## Context

ADR 0009 chose a grammar crate for each language. Fish scripts and Dockerfiles had no colors. The
user asked for them.

## Decision

- Add `tree-sitter-fish` 3.6 (MIT) behind the default-on feature `lang-fish`. Language id `fish`:
  the extension `fish` and a `fish` shebang. The crate has the old API (`language()`, not
  `LANGUAGE`), but it needs only `tree-sitter >= 0.22`, so it works with 0.27.
- Add `tree-sitter-containerfile` 0.9 (MIT) behind `lang-dockerfile`. Language id `dockerfile`:
  the files `Dockerfile`, `Containerfile`, `Dockerfile.*` and the extension `dockerfile`. It reads
  Dockerfiles and Containerfiles.
- Do not use `tree-sitter-dockerfile` 0.2.0. It depends on `tree-sitter` 0.20, which would build a
  second runtime with a different `Language` type.
- Use the highlight queries of the crates. The Containerfile query marks comments with `@spell`.
  That name is a hint for a spell checker, not a color, and it hid the `@comment` capture. The
  highlighter drops `spell` and `nospell` captures (`syntax::is_hint`).
- The Neovim name `escape` (Go, Python, JSON) is an alias of `string.escape`.
  `tests/syntax.rs::every_scope_has_a_style` fails if a query of a built-in grammar uses a scope
  that the theme does not style.

## Consequences

- No injections: the shell text after `RUN` is not highlighted as Bash.
- The binary grows by two parsers. The Phase 3 limit is 15 MB (ADR 0009).
