//! Bounded-depth proptest generators for structural OWL 2 values, adapted from
//! the tests of `owl-structural-model`. Anonymous individuals share one scope,
//! as in a document.
#![allow(dead_code, unused_imports, reason = "each test binary uses a part")]

mod axiom;
mod axiom_schema;
mod expression;
mod leaf;

pub use axiom::{axiom, families};
pub use leaf::{annotations, iri};
