//! The language server client.
//!
//! | Module | Contents |
//! |---|---|
//! | `json` | the JSON value, parser and printer |
//! | `transport` | the `Content-Length` framing |
//!
//! See `docs/lsp.md`.

pub mod json;
pub mod transport;
