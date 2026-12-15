# ADR 0013: the `graph` xtask

## Context

The user wants to see which parts of vibi are coupled, and which parts have a wide blast radius
when they change. Three pictures answer this: a graph of modules, a graph of types and a graph of
functions. Later the same data must answer graph queries (neighbors, closeness centrality).

`rust-analyzer lsif` writes the index of a project as JSON lines, with no editor and no language
server session. It lists every symbol use and the definition of that symbol. It does not say what
a symbol is, or where a function body starts.

## Decision

- `cargo xtask graph` runs `rust-analyzer lsif .` (or reads a saved dump with `--lsif FILE`).
- A small JSON reader in `xtask/src/graph/json.rs` reads the dump. We do not add `serde_json`.
- `xtask` depends on `tree-sitter` 0.27 and `tree-sitter-rust` 0.24. These are the crates and the
  versions that the editor already uses (ADR 0009), so the lock file gains no new package. The
  parse tree gives the exact span of each function, signature, struct and `impl` block. The LSIF
  data alone cannot give them.
- The task writes `modules`, `types` and `functions` as `.svg` pictures and as `.json` graphs
  (nodes, weighted edges, fan-in, fan-out, closeness). The files go to `target/graph/` by default.
- The task writes four HTML pages: `index.html` (the guide) and one full-screen page for each graph.
  Each page is one file. It holds the text, the layout and the metrics as JSON, and a small viewer
  script. It uses no network and no library, so it works offline and cannot go out of date: the
  task writes it from the same data as the pictures.
- The viewer draws on a `<canvas>`, not as SVG elements. A first version used SVG. The function
  graph has about 1,500 circles and 3,200 curves, and each hover and each pan touched all of them.
  The canvas version builds the shapes once as `Path2D` objects, finds the node under the pointer
  with a grid, and draws one frame in well under a millisecond of script time.
- Each selection is an entry in the browser history (`#n12`, `#g3`, `#c2`), so Back and Forward work.
- The layout is computed in Rust: a force layout of the groups, then a force layout of the nodes
  inside each group. No graph library or graph tool is needed.

## Consequences

- The task needs `rust-analyzer` on the `PATH` (it is a `rustup` component).
- The call graph has static edges only. A call through a trait object points to the trait method,
  not to the implementations.
- A reference inside a macro call is found by `rust-analyzer`, but code that a macro generates
  is not in the index.
