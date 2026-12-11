//! The real terminal: raw mode, escape sequences and input decoding.
//!
//! This is the only layer that touches the terminal (with `app`). All
//! `unsafe` code is in `sys.rs`. See `docs/terminal.md`.

pub mod backend;
pub mod decode;
pub mod escape;
pub mod keytest;
pub mod probe;
pub mod raw;
pub mod sys;
