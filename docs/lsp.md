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
