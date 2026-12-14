# ADR 0011: the Ruby grammar

## Context

ADR 0009 chose tree-sitter and a grammar crate for each language. Ruby had no grammar, so Ruby
files had no colors. The user asked for them.

## Decision

- Add `tree-sitter-ruby` 0.23 (MIT) as the optional dependency of the default-on feature
  `lang-ruby`, as for the other grammars.
- The language id is `ruby`. Files with the extensions `rb`, `rake`, `gemspec` and `ru`, the files
  `Gemfile`, `Rakefile`, `Guardfile`, `Podfile`, `Brewfile` and `Vagrantfile`, and a `ruby`
  shebang use it.
- Use the highlight query of the crate, without its first two patterns. The first marks each
  identifier as `variable`, and the first pattern wins, so method names stayed uncolored. The
  second marks each identifier as a method unless `#is-not? local` holds. That predicate needs a
  locals query, and vibi has none. The code is `languages::ruby_query`. If the crate changes the
  start of its query, the strip does nothing and `tests/syntax.rs` fails.
- No text object query for Ruby yet. `af`, `ac` and `]f` use the ladder of `docs/widen.md`.

## Consequences

- The binary grows by the size of the Ruby parser. The Phase 3 limit is 15 MB (ADR 0009).
- The build needs a C++ compiler for the scanner of the grammar. Any Xcode that builds Rust has one.
