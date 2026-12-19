//! Every reason to reject a document.

use thiserror::Error;

use super::fault::{
    ArgumentFault, ConstructFault, EncodingFault, ExtensionFault, ForbiddenValue, GraphFault,
    HeaderFault, ImportFault, IriFault, JsonFault, LimitKind, LineFault, LiteralFault, PrefixFault,
    PrettyFault,
};
use crate::{Construct, ErrorCode};

/// Why a document is rejected. Each kind has one stable [`ErrorCode`].
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ErrorKind {
    /// `E01`
    #[error(transparent)]
    Header(#[from] HeaderFault),
    /// `E02`
    #[error(transparent)]
    Encoding(#[from] EncodingFault),
    /// `E03`
    #[error("unsupported OWL/JSON version {0:?}")]
    UnsupportedVersion(Box<str>),
    /// `E04`
    #[error(transparent)]
    Json(#[from] JsonFault),
    /// `E05`
    #[error("member {0:?} is not allowed here")]
    UnexpectedMember(Box<str>),
    /// `E06`
    #[error(transparent)]
    Construct(#[from] ConstructFault),
    /// `E07`
    #[error("the construct key is missing or not the first member")]
    MissingConstructKey,
    /// `E08`
    #[error(transparent)]
    Arguments(#[from] ArgumentFault),
    /// `E09`
    #[error("{0} is not allowed in OWL/JSON")]
    Forbidden(#[from] ForbiddenValue),
    /// `E10`
    #[error(transparent)]
    Iri(#[from] IriFault),
    /// `E11`
    #[error(transparent)]
    Prefix(#[from] PrefixFault),
    /// `E12`
    #[error(transparent)]
    Literal(#[from] LiteralFault),
    /// `E13`
    #[error("a cardinality must be a string of decimal digits without leading zeros")]
    Cardinality,
    /// `E14`
    #[error("{0:?} is not an anonymous individual label")]
    AnonymousLabel(Box<str>),
    /// `E15`
    #[error(transparent)]
    Line(#[from] LineFault),
    /// `E16`
    #[error(transparent)]
    Pretty(#[from] PrettyFault),
    /// `E17`
    #[error("version without ontology")]
    VersionWithoutOntology,
    /// `E18`
    #[error("second construct key {0}")]
    SecondConstructKey(Construct),
    /// `E19`
    #[error(transparent)]
    Extension(#[from] ExtensionFault),
    /// `E20`
    #[error(transparent)]
    Graph(#[from] GraphFault),
    /// `E21`
    #[error("the document has named graphs; flatten or preserve them explicitly")]
    GraphsNotAccepted,
    /// `E24`
    #[error(transparent)]
    Limit(#[from] LimitKind),
    /// `E25`
    #[error("{construct} is unary, but the data range has arity {arity}")]
    UnaryRange {
        /// `DataOneOf` or `DatatypeRestriction`.
        construct: Construct,
        /// The arity the position requires.
        arity: usize,
    },
    /// `E26`
    #[error(transparent)]
    Import(#[from] ImportFault),
}

impl ErrorKind {
    /// The specification's code.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::Header(_) => ErrorCode::E01,
            Self::Encoding(_) => ErrorCode::E02,
            Self::UnsupportedVersion(_) => ErrorCode::E03,
            Self::Json(_) => ErrorCode::E04,
            Self::UnexpectedMember(_) => ErrorCode::E05,
            Self::Construct(_) => ErrorCode::E06,
            Self::MissingConstructKey => ErrorCode::E07,
            Self::Arguments(_) => ErrorCode::E08,
            Self::Forbidden(_) => ErrorCode::E09,
            Self::Iri(_) => ErrorCode::E10,
            Self::Prefix(_) => ErrorCode::E11,
            Self::Literal(_) => ErrorCode::E12,
            Self::Cardinality => ErrorCode::E13,
            Self::AnonymousLabel(_) => ErrorCode::E14,
            Self::Line(_) => ErrorCode::E15,
            Self::Pretty(_) => ErrorCode::E16,
            Self::VersionWithoutOntology => ErrorCode::E17,
            Self::SecondConstructKey(_) => ErrorCode::E18,
            Self::Extension(_) => ErrorCode::E19,
            Self::Graph(_) => ErrorCode::E20,
            Self::GraphsNotAccepted => ErrorCode::E21,
            Self::Limit(_) => ErrorCode::E24,
            Self::UnaryRange { .. } => ErrorCode::E25,
            Self::Import(_) => ErrorCode::E26,
        }
    }
}
