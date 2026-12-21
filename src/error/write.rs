//! A failed write.

use sort_governor::SorterError;
use thiserror::Error;

use crate::{ErrorCode, LabellingLimit};

/// A value that cannot be written, or a destination that failed.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WriteError {
    /// The destination failed. The writer stops.
    #[error("writing the OWL/JSON destination failed")]
    Io(#[from] std::io::Error),
    /// The external sort of the canonical form failed.
    #[error("sorting the canonical form failed")]
    Sort(#[from] SorterError),
    /// The header must be written once, before the first axiom.
    #[error("the header must be written once, before the first axiom")]
    Order,
    /// The writer already failed and does not continue.
    #[error("the writer stopped at an earlier error")]
    Stopped,
    /// `E14`: the label of an anonymous individual cannot be written.
    #[error("{0:?} is not an anonymous individual label")]
    AnonymousLabel(Box<str>),
    /// Anonymous individuals of several documents. Their labels share one
    /// scope in the output, so equal labels would become one individual.
    #[error("anonymous individual {0:?} belongs to another scope than the ones before")]
    SeveralScopes(Box<str>),
    /// `E20`: the axiom names a graph, but the header does not declare the
    /// extension.
    #[error("the axiom names a graph, but the header does not declare the graph extension")]
    UndeclaredGraph,
    /// `E23`: labelling the anonymous individuals of the canonical form
    /// exceeded a limit. The document is valid.
    #[error("labelling the anonymous individuals takes {0}")]
    LabellingLimit(#[from] LabellingLimit),
    /// `E24`: an axiom with anonymous individuals nests deeper than the
    /// canonical writer supports.
    #[error("the axiom nests too deeply for the canonical form")]
    NestingDepth,
    /// `E25`: a data range whose arity does not fit its position.
    #[error("the data range has arity {found}, but its position requires {required}")]
    DataRangeArity {
        /// The arity of the range.
        found: usize,
        /// The arity of the position.
        required: usize,
    },
}

impl WriteError {
    /// The specification's code, if it has one for this error.
    #[must_use]
    pub const fn code(&self) -> Option<ErrorCode> {
        Some(match self {
            Self::AnonymousLabel(_) => ErrorCode::E14,
            Self::UndeclaredGraph => ErrorCode::E20,
            Self::LabellingLimit(_) => ErrorCode::E23,
            Self::NestingDepth => ErrorCode::E24,
            Self::DataRangeArity { .. } => ErrorCode::E25,
            Self::Io(_) | Self::Sort(_) | Self::Order | Self::Stopped | Self::SeveralScopes(_) => {
                return None;
            }
        })
    }
}
