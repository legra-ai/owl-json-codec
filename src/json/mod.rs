//! JSON without a document model: a cursor over complete text, and a framer
//! that finds where a value ends in a stream.

mod cursor;
mod fault;
mod framer;
mod string;

pub(crate) use cursor::{Cursor, TextEnd, ValueKind};
pub(crate) use fault::{Fault, Parsed, WithinPath};
pub(crate) use framer::{Framer, Framing};
