//! Typed errors: what is wrong, where, and the specification's code for it.

mod fault;
mod kind;
mod read;

pub use fault::{
    ArgumentFault, ConstructFault, EncodingFault, ExtensionFault, ForbiddenValue, GraphFault,
    HeaderFault, ImportFault, IriFault, JsonFault, LimitKind, LineFault, LiteralFault, PrefixFault,
    PrettyFault,
};
pub use kind::ErrorKind;
pub use read::{DocumentError, ReadError};
