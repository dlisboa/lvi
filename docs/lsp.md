# The language server client

lvi talks to language servers with its own JSON code and std threads. There is no `serde` and no
async runtime (spec §4).

## 1. JSON

Code: `src/lsp/json.rs`.

`Json` is a plain enum. Two choices differ from a general JSON library:

- `Json::Obj` is a `Vec<(String, Json)>`, not a map. It keeps the input order, so a printed message
  is equal to the message a test wrote. LSP objects are small, so a linear `get` is fast enough.
- An integer that fits in an `i64` is `Json::Int`. Request ids, line numbers and versions stay exact.
  Other numbers are `Json::Num(f64)`.

The parser is a recursive descent over bytes. It rejects input nested deeper than `MAX_DEPTH`
(128), so a bad server cannot overflow the stack. `\uXXXX` escapes decode surrogate pairs; a lone
surrogate becomes U+FFFD.

Build messages with `obj!`; each value goes through `Json::from`:

```rust
let msg = obj! { "jsonrpc" => "2.0", "id" => 1, "method" => "shutdown" };
```

## 2. Transport

Code: `src/lsp/transport.rs`.

```text
Content-Length: 52\r\n
\r\n
{"jsonrpc":"2.0","id":1,"method":"initialize",...}
```

`write_message` prints the body, then writes the header and the body in one write and flushes.
`read_message` reads header lines up to the empty line, uses only `Content-Length`, then reads
exactly that many bytes with `read_exact`. A pipe can return a message in many small reads; the
`BufRead` hides that. A body larger than 64 MiB is an error.

## 3. Threads and the client

Code: `src/lsp/client.rs`.

```text
             Registry / Client::send ──mpsc──▶ writer thread ──stdin──▶ server
App::run ◀──Event::Lsp(id, Message)── reader thread ◀──stdout── server
                                                   server stderr ──▶ ~/Library/Logs/lvi/lsp-<lang>.log
```

Each server has a writer thread and a reader thread. They hold no editor state. The main thread
sends a message by a channel send, so a slow server never blocks a key. At the end of the stream
the reader sends `LspEvent::Exited`; the app shows "The rust language server exited" and goes on.

A `Spawner` starts a server and returns its streams (`Connection`). The app uses
`process_spawner`, which looks up the program on `PATH` and runs it in the project root. Tests
use `testing::fake_lsp::FakeLsp`, a server in a thread of the test process that talks over two
`std::io::pipe`s. So the tests need no server program, and they run the real client code.

## 4. The registry and the handshake

Code: `src/lsp/registry.rs`, `src/config/lsp.rs`.

`Registry::ensure_for(language, path)` returns the server for a file:

1. Take the `ServerSpec`s of the language, in order (`cfg.lsp.servers`).
2. Find the root: the nearest directory above the file with a marker of the spec (`Cargo.toml`,
   `.git` …), else the directory of the file.
3. If a live server for `(spec, root)` exists, use it. Else start one. If it does not start (the
   program is not on `PATH`), remember the failure and try the next spec.

```mermaid
sequenceDiagram
  participant A as App
  participant R as Registry
  participant S as server
  A->>R: ensure_for("rust", main.rs)
  R->>S: initialize (positionEncodings: utf-32, utf-16)
  Note over R: not ready: messages wait in the queue
  S-->>R: result.capabilities (positionEncoding)
  R->>S: initialized
  R->>S: the queued messages
  R-->>A: Incoming::Initialized
  A->>S: didOpen (next sync)
```

The registry answers requests from the server itself: `workspace/configuration` gets `null` for
each item, and other requests (`client/registerCapability`, `window/workDoneProgress/create`) get
`null`.

## 5. Document sync

Code: `src/app/lsp.rs`, `src/editor/lsp_state.rs`, `src/lsp/protocol.rs`.

A document that a server has open has `Document::lsp: Some(DocLsp)`. While it is `Some`,
`Document::apply` records each changeset with the text before it (a rope clone is O(1)). Undo,
redo and reload record `LspChange::Full`, because their changesets have no old text.

After each event, `App::sync_lsp` compares each document with its server:

| Document state | Sent |
|---|---|
| a path and a language, no server yet | start the server |
| server ready, not opened (`version == 0`) | `didOpen`, version 1 |
| changes recorded | one `didChange`, version + 1 |
| saved | `didSave` |
| the document is gone | `didClose` |

The changes wait in the document until the server is ready, so every position uses the encoding
that the server chose.

### Incremental changes

`changeset_to_lsp_edits(cs, old, enc)` turns one changeset into content changes. A server applies
the changes of one `didChange` in order, each to the result of the one before. The function emits
the edits of a changeset from the end of the text to the start. Then the positions of each edit
are still positions in `old`, and no position needs a second conversion:

```text
old:   foo↵bar foo↵        changeset: [0,3) → quux, [8,11) → quux
sent:  1:4–1:7 "quux", then 0:0–0:3 "quux"
```

A `didChange` with several changesets (several commands between two events) sends their edits in
order; each changeset has its own old text.

### Positions

`lsp::position` converts char indices to `(line, character)`. With `utf-32`, `character` is the char
offset in the line. With `utf-16` (the LSP default), a char above U+FFFF counts 2. A position in the
middle of a surrogate pair rounds down, and a position past the end of a line is clamped.

## 6. Diagnostics

`textDocument/publishDiagnostics` replaces `Document::diagnostics`. Each `Diagnostic` has a char
range, and `Document::apply` maps it through each edit, so the signs stay on their text until the
server sends new ones. The plan put the diagnostics in a map in `Editor`; they are in `Document`
because the document maps them in the same place as its marks.

- The gutter gets one more column while a document has diagnostics. It shows `●` on each line where
  a diagnostic starts, in the color of the most severe one.
- `]d` and `[d` go to the next and previous diagnostic, with wrap-around, and clear the message.
- In normal mode with no message, the message line shows the diagnostic under the cursor.

## 7. Commands

| Command | Action |
|---|---|
| `lvi --health` | Each server: found on `PATH` or not, its languages, and its root for the current directory. |
| `:lsp-log` | Open the log of the server of this buffer (its stderr). |
| `:lsp-stop` | Stop the server (`shutdown`, `exit`). It stays stopped for its buffers. |
| `:lsp-restart` | Stop the server, then start it again at the next sync. |
