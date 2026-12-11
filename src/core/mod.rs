//! Pure text algorithms. This layer has no I/O and imports nothing from
//! the rest of lvi. See `docs/text-model.md` and `docs/rope.md`.

pub mod changeset;
pub mod chars;
pub mod line_ending;
pub mod position;
pub mod width;
