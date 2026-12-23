//! From JSON text to structural values. No I/O happens here.

mod annotation;
mod arguments;
mod axiom;
mod axiom_kinds;
mod class_expression;
mod data_range;
mod header;
mod literal;
mod parser;
mod property;
mod term;

pub(crate) use axiom::{AxiomPlace, Placed};
pub(crate) use header::HeaderText;
pub(crate) use parser::{Context, GRAPH, Parser};
