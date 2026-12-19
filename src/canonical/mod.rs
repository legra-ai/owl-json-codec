//! The canonical form: one byte sequence per ontology document.

mod line;
mod numbering;
mod writer;

pub use writer::CanonicalWriter;
