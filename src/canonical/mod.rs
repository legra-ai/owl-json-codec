//! The canonical form: one byte sequence per ontology document.
//!
//! The specification's section *Labelling anonymous individuals* defines the
//! labels. [`numbering`] and [`ties`] compute them with external sorts, and
//! hold one cluster of tied individuals in memory at a time, for [`search`].

mod cluster;
mod components;
mod cuts;
mod folding;
mod hasher;
mod limits;
mod line;
mod numbering;
mod part;
mod search;
mod sorts;
mod states;
mod tangle;
mod ties;
mod twins;
mod work;
mod writer;

pub use limits::{CanonicalLimits, LabellingLimit};
pub use writer::CanonicalWriter;
