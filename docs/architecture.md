# Architecture

vibi is one crate: a library and a thin binary. A second crate, `xtask`, holds developer tasks.
The library has six layers. Each layer imports only the layers below it.

```mermaid
flowchart TB
  main["main.rs<br/>command-line arguments"] --> app
  input["term: input thread<br/>stdin bytes → KeyEvent"] -->|Event::Key| app
  lsp["lsp: reader threads"] -->|Event::Lsp| app
  jobs["job: workers<br/>rg, git, walk, :sh"] -->|Event::Job| app
  app["app.rs<br/>event loop"] --> keys["input<br/>Pending + Keymap<br/>keys → Action"]
  keys --> cmds["commands<br/>normal, insert, ex"]
  cmds --> editor["editor<br/>documents, views, mode, registers"]
  editor --> core["core<br/>pure text algorithms"]
  app --> ui["ui<br/>draws the Editor into a Surface"]
  ui --> backend["term::Backend<br/>real terminal or TestBackend"]
  config["config/user_config.rs"] -.-> editor
  config -.-> keys
  config -.-> ui
```

## Layers

**`core`** holds pure functions and plain data: positions, character classes, changesets, cursors,
the undo history, motions, text objects and search. It imports only `ropey` and `unicode-width`.
It has no I/O. Most unit tests are here.

**`editor`** holds the state: documents (a rope, a path, a history), views (cursors and scroll
position), the window layout, the mode, the registers and the message line. It changes text only
through `core` changesets.

**`input`** turns keys into actions. `Keymap` is a trie of key sequences for each mode. `Pending`
is the vi state machine for counts, registers, operators and motions.

**`commands`** holds the functions that the actions run: motions, operators, insert-mode keys and
ex commands. Each command gets a `Context` with the `Editor`, the count and the register.

**`ui`** draws the `Editor` into a `Surface`, which is a grid of styled cells. It reads the editor
and never changes it.

**`term`** is the only layer that touches the real terminal: raw mode through FFI, the escape
sequences, input decoding and the `Backend` that writes a frame.

**`app`** connects the layers. It receives events from a channel, runs the commands, draws a frame
and sends the changed cells to the backend.

**`lsp`** is the language server client: JSON, the transport, the client threads, the registry
of servers and the protocol messages. It imports `core`, `editor` (for `Diagnostic`) and `config`
(for `ServerSpec`). It does not change the `Editor`: `app::lsp` applies what servers send. See
[lsp.md](lsp.md).

**`testing`** contains the headless harness, the snapshot helper, the pty, the VT parser and the
SVG export. Tests and `xtask` use it.

## The dependency rule

Arrows point down only. A review rejects an import that points up, for example `core` that imports
`editor`, or `ui` that changes the `Editor`. With this rule, you can test each layer alone, and you
can read the code bottom-up.

### The one exception: `config`

`config::Config` holds values whose types come from other layers: the `Theme` (from `ui`) and the
`Keymaps` (from `input`) and the `LspConfig` (with `Json` from `lsp`). `Editor` owns a `Config`. Thus `editor` reaches types of higher layers
through `config`. This is permitted because `config` holds data only: it has no logic and it
calls no code in those layers. Do not add functions to `config` that call into `ui`, `input` or
`commands`.

## Threads

There is one main thread. It owns the `Editor`. Other threads only produce events:

- The input thread reads stdin and sends `Event::Key`, `Event::Paste` and `Event::Resize`.
- Each language server has a reader thread and a writer thread (`lsp::client`). The reader sends
  `Event::Lsp`. The main thread sends messages through a channel to the writer, so it never waits
  for a server.
- The file picker and live grep run a job on a worker thread (`src/job.rs`). The worker puts items
  in the queue of its job, in batches, and sends `Event::Job` when the queue was empty. After
  each event, `App::handle_event` calls `Compositor::poll`, and the picker takes the items. `job`
  imports nothing from the project: the app gives it a `Waker` that sends the event. A job
  that runs `rg` or `git` registers the child process. Dropping the `Job` (the picker closes, the
  query changes, `<C-c>`) sets the cancel flag, kills the child and reaps it. The main thread never
  joins a worker. `:sh` uses the same machinery: its job runs the command and sends the lines of
  output (`ShellOutput`, `src/ui/shell_output.rs`).

The main thread never blocks on I/O, except to save a file.
