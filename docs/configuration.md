# Configuration

lvi has no configuration file. The configuration is Rust code (ADR
[0004](adr/0004-config-as-rust-code.md)). To change it, edit one file and rebuild.

## How to change a setting

1. Open `src/config/user_config.rs`.
2. Change the defaults in the function `user_config`:

   ```rust
   pub fn user_config(cfg: &mut Config) {
       cfg.options.tab_width = 2;
       cfg.options.scrolloff = 8;
       cfg.options.cursorline = false;
   }
   ```

3. Rebuild and install:

   ```sh
   cargo install --path .
   ```

A wrong field name or a wrong type is a compile error. You see the error before lvi starts.

## How it works

```mermaid
flowchart LR
  default["Config::default()<br/>options + theme"] --> user["user_config(&mut cfg)<br/>your changes"]
  user --> load["Config::load()"]
  load --> editor["Editor::new(config)"]
```

- `Config::default()` holds the defaults: `Options::default()` and `themes::default_dark()`.
- `Config::load()` takes the defaults and runs `user_config`. The binary uses `Config::load()`.
- Tests use `Config::default()`. A change in `user_config.rs` does not change test results.

## Options

`src/config/options.rs`:

| Field | Default | Meaning |
|---|---|---|
| `tab_width` | `4` | The width of a tab stop, in cells. |
| `expand_tab` | `true` | `<Tab>` inserts spaces (Task 1.10). |
| `scrolloff` | `5` | The minimum number of lines above and below the cursor. |
| `number` | `true` | Show line numbers. |
| `relative_number` | `false` | Show relative line numbers (Phase 3). |
| `cursorline` | `true` | Highlight the line of the cursor. |
| `esc_timeout_ms` | `25` | The wait after a lone Esc byte (see [terminal.md](terminal.md)). |
| `which_key_delay_ms` | `300` | The wait before the which-key popup (Phase 2). |

## Theme

`cfg.theme` is a `ui::theme::Theme`: one `Style` for each part of the UI. To change one color:

```rust
use crate::ui::style::{Color, Style};

cfg.theme.cursorline = Style::new().bg(Color::hex(0x2a_2f_45));
```

`config::themes::default_dark()` builds the default theme from a small palette. Phase 3 adds a
light theme, automatic dark/light from the macOS appearance, and syntax colors.

## Coming later

- Key bindings (Task 1.8): `cfg.keys.normal("<C-s>", &cmd::write)`. A binding refers to a command
  value, so a wrong command name is a compile error. A bad key notation fails at start-up, and a
  test checks each default binding.
- Language servers (Phase 2): `cfg.lsp.server("rust", ["rust-analyzer"])`.
