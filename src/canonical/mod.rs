//! The canonical form: one byte sequence per ontology document.
//!
//! The specification's section *Labelling anonymous individuals* defines the
//! labels. [`numbering`] and [`ties`] compute them with external sorts, and
//! hold one cluster of tied individuals in memory at a time, for [`search`].

mod cluster;
mod components;
mod cuts;
mod filling;
mod folding;
mod hasher;
mod limits;
mod line;
mod note;
mod numbering;
mod part;
mod search;
mod snapshot;
mod sorts;
mod states;
mod tangle;
mod template;
mod ties;
mod token;
mod twins;
mod view;
mod work;
mod writer;

pub use limits::{CanonicalLimits, LabellingLimit};
pub use writer::CanonicalWriter;
