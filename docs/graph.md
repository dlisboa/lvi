# Code graphs

`cargo xtask graph` draws three pictures of vibi and writes the data behind them. Use the pictures
to see which parts are coupled. Use the data (or the list that the task prints) to see which parts
have a wide blast radius.

```sh
cargo xtask graph                      # runs rust-analyzer, writes target/graph/
cargo xtask graph --lsif dump.lsif     # reuse a saved `rust-analyzer lsif .` dump
cargo xtask graph --only types         # one graph: modules, types or functions
cargo xtask graph --tests              # also read the files in tests/
cargo xtask graph --keep-isolated      # keep types and functions that have no edge
```

| Graph | Node | Edge `A -> B` |
|---|---|---|
| `modules` | a module (a file), grouped by top-level module | A uses a name that B defines |
| `types` | a struct, enum, union, trait or type alias | A has a field of type B, a method of A takes or returns B, or A implements B |
| `functions` | a function or a method, grouped by type (or by module for free functions) | A calls B |

The task also writes four pages. Open `index.html` first: it is the guide (how to read the graphs, the
metrics, the caveats) and it links to the maps. `modules.html`, `types.html` and `functions.html` are
one full-screen page for each graph. They need no network. They are not written when you use `--only`.

In a map page:

- Click a circle to see its numbers, what uses it and what it uses. The rings show its blast radius.
- The sidebar has its own scroll. Each click on a node, a group or a color is a step in the history:
  use ◀ ▶, `Alt`+`←`/`→` or the browser buttons. `S` hides the sidebar.
- A plain scroll moves the map. `Ctrl`/`⌘` + scroll or a pinch zooms.
- *About this map* has the edge rules, what to look for and the caveats of that graph. The module map
  also has a *Group matrix* for the layer rules.

Each graph has two files: `NAME.svg` and `NAME.json`. Open the `.svg` in a browser. The size of a
circle is the number of nodes that use it. A mouse over a node shows its edges and its neighbors.
The picture follows the light or dark setting of the system.

## The JSON files

```json
{ "title": "Types",
  "nodes": [{"id":0, "label":"Editor", "group":"editor", "detail":"struct editor::Editor (src/editor/mod.rs:60)",
             "fan_in":12, "fan_out":9, "blast":48, "closeness":0.31}],
  "edges": [{"from":0, "to":3, "weight":4, "kinds":{"field":1, "param":3}}] }
```

- `fan_in`: the nodes that use this node directly. `fan_out`: the nodes that it uses.
- `blast`: the nodes that use this node directly or through others. This is the blast radius of a
  change.
- `closeness`: harmonic closeness centrality, from 0 to 1. Edge direction is ignored.
- `kinds` counts the uses by kind: `use`, `call`, `field`, `alias`, `bound`, `param`, `return`, `impl`.

## How it works

1. `rust-analyzer lsif .` lists every name use and the definition of the name (about 10 s).
2. `source.rs` parses each file with tree-sitter. This gives the span of each function, type and
   `impl` header, and says if a span is test code (`#[cfg(test)]`, `#[test]`). Test code is left
   out.
3. `analysis.rs` joins the two. A use inside a struct is a field. A use inside a parameter list or
   a return type is a method signature. A use inside a body is a call or a plain use.
4. `layout.rs` places the groups with a force layout, then the nodes inside each group. The result
   is the same on each run.
5. `svg.rs` draws the picture.

## Limits

- Calls are static. A call through a trait object points to the trait method.
- Code that a macro generates is not in the index. A name inside a macro call is.
- A function that is only a value (`map(helper)`) counts as a call.
- ADR 0013 has the reasons for the design.
