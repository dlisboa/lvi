# The life of a key press

This page shows the full path of one key press, from the terminal to the next frame, on one page.
The walkthroughs follow real keys through this path in detail:

- [walkthroughs/movement-key.md](walkthroughs/movement-key.md): `w`, a motion.
- [walkthroughs/edit-key.md](walkthroughs/edit-key.md): `x` and `ciwfoo<Esc>` (Task 1.9).
- [walkthroughs/save-to-disk.md](walkthroughs/save-to-disk.md): `:w<CR>` (Task 1.11).

```mermaid
sequenceDiagram
  participant T as terminal
  participant I as input thread<br/>(event.rs)
  participant D as Decoder<br/>(term/decode.rs)
  participant A as App<br/>(app.rs)
  participant P as Pending<br/>(input/pending.rs)
  participant K as Keymap<br/>(input/keymap.rs)
  participant C as commands::execute
  participant E as Editor / core
  participant U as ui::render
  participant B as TerminalBackend
  T->>I: bytes on stdin (poll + read)
  I->>D: feed(bytes)
  D-->>I: DecodedInput::Key
  I->>A: Event::Key over the mpsc channel
  A->>P: push(key, &keymaps)
  P->>K: lookup(keys so far)
  K-->>P: Found(Action) / Prefix / NotFound
  P-->>A: Step::Run(Resolved)
  A->>C: execute(&mut editor, resolved)
  C->>E: move cursors, or apply a ChangeSet
  Note over A: after all queued events
  A->>E: prepare_frame(w, h): layout + scroll
  A->>U: render(&editor, &mut frame)
  U-->>A: CursorState
  A->>B: draw(frame, prev, cursor)
  B->>T: one write: SYNC_BEGIN … changed cells … SYNC_END
```

## Threads and batching

- The **input thread** owns the `Decoder`. It blocks in `poll`. It waits 25 ms after a lone Esc
  byte, and wakes every 100 ms to check the resize flag that the `SIGWINCH` handler sets.
- The **main thread** owns the `Editor`. `App::run` takes the first event with `recv`, then all
  queued events with `try_iter`, and draws **one frame for the batch**. A paste of many keys or a
  key repeat then gives one frame, not one frame for each key.
- `App::handle_event` and `App::render` are public. The headless `Harness` calls them directly,
  with a `TestBackend` and no thread, so tests run the same code as the terminal.

## Where each step lives

| Step | Code |
|---|---|
| read and decode | `src/event.rs:input_loop`, `src/term/decode.rs:feed` |
| event loop | `src/app.rs:run`, `src/app.rs:handle_event` |
| key → command | `src/input/pending.rs:push`, `src/input/keymap.rs:lookup` |
| run the command | `src/commands/mod.rs:execute` |
| layout and scroll | `src/editor/mod.rs:prepare_frame`, `src/editor/view.rs:scroll_to_cursor` |
| draw | `src/ui/render.rs:render` |
| write the diff | `src/term/backend.rs:draw`, `src/ui/surface.rs:diff` |
