//! From structural values to compact JSON text. No I/O happens here.

mod axiom;
mod class_expression;
mod codes;
mod data_range;
mod header;
mod labels;
mod layout;
mod renderer;
mod set;
mod text;

pub(crate) use codes::Codes;
pub(crate) use labels::{Collected, Found};
pub(crate) use layout::Layout;
pub(crate) use renderer::{Rendered, Renderer};
