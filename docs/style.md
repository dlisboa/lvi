# Writing style and commits

## Simplified Technical English (ASD-STE100)

Use STE for docs, code comments and commit messages. The reader is an expert developer. Do not
explain general Rust, terminals or vi. Explain the parts that are specific to vibi in depth.

### Checklist

1. Write short sentences. A procedure sentence has 20 words or fewer. A description sentence has 25 words or fewer.
2. Write one instruction in one sentence.
3. Use the active voice. Write "`apply` changes the rope", not "the rope is changed by `apply`".
4. Use the imperative for procedures: "Run `cargo xtask check`."
5. Use one word for one meaning. Use the term from [glossary.md](glossary.md) each time. Do not use synonyms ("position" and "offset" for the same thing).
6. Do not use idioms or slang: "basically", "just", "kind of", "under the hood", "a bit".
7. Do not use "-ing" forms as nouns where a verb is possible. Write "To find the line, …", not "Finding the line is done by …".
8. Put the condition first: "If the file is missing, vibi opens an empty buffer."
9. Write a list for steps or for three or more items.
10. Use a table to compare things.
11. In comments, say *why*. The code already says *what*.

### Depth

- General knowledge: one line or nothing. For example, do not explain what raw mode is.
- vibi-specific knowledge: explain in depth, with a diagram. Examples are the rope, changesets, the pending-key machine, motion kinds and the render diff.
- Common code paths: follow them step by step in `docs/walkthroughs/`, with a `file.rs:function` reference at each step.

### Diagrams

- Use Mermaid for flows, sequences and state machines.
- Use hand-written SVG in `docs/diagrams/` for data structures, such as rope trees and changesets.
- An SVG uses a monospace font. It sets colors in a `<style>` block with a `prefers-color-scheme: dark` rule, so it is easy to read on light and dark pages.
- Labels use glossary terms.

## Commits

Use Conventional Commits.

```
type(scope): imperative subject, 72 characters or fewer

Body wrapped at 72 columns. Say what changed and why. Name each
decision that a reviewer cannot see in the diff.
```

- Types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `perf`.
- Scopes: `core`, `editor`, `input`, `commands`, `ex`, `ui`, `term`, `lsp`, `syntax`, `xtask`, `docs`.
- Use a subject-only commit only for a very simple change: a typo, a rename or a version bump.
- Do not add trailers: no `Co-Authored-By`, no agent or session lines, no "Generated with" line.

### Example

```
feat(core): add changesets with apply, invert and position mapping

A ChangeSet is a list of Retain, Delete and Insert ops that covers
the full document. All edits go through this type, so one value
gives the undo record, the multi-cursor edit and the position map.

ChangeSet::push merges adjacent ops of the same kind and drops
zero-length ops. Equal edits then give equal changesets, and the
tests can compare them directly.
```
