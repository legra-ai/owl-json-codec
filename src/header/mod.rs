//! The header: everything about an ontology that is not an axiom.

mod extension;
mod import;
mod prefixes;
mod value;

pub use extension::Extension;
pub use import::{ImportEntry, ImportLocation, LocationError};
pub use prefixes::{PrefixDeclarationError, Prefixes};
pub use value::{FORMAT_VERSION, Header};

pub(crate) use prefixes::SYNTAX;
