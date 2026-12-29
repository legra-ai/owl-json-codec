//! A failed read.

use rdf_structural_model::DocumentPosition;
use thiserror::Error;

use super::kind::ErrorKind;
use crate::{ErrorCode, JsonPath};

/// A rejected document: the first error in its byte stream.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{code} at {position}, {path}: {kind}", code = kind.code())]
pub struct DocumentError {
    kind: ErrorKind,
    position: DocumentPosition,
    path: JsonPath,
}

impl DocumentError {
    pub(crate) fn new(kind: ErrorKind, position: DocumentPosition, path: JsonPath) -> Self {
        Self {
            kind,
            position,
            path,
        }
    }

    /// The specification's code.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        self.kind.code()
    }

    /// What is wrong.
    #[must_use]
    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    /// Where it is in the document: its line and byte.
    #[must_use]
    pub fn position(&self) -> DocumentPosition {
        self.position
    }

    /// The JSON path of the offending value.
    #[must_use]
    pub fn path(&self) -> &JsonPath {
        &self.path
    }
}

/// A reader that cannot continue.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ReadError {
    /// The source failed.
    #[error("reading the OWL/JSON source failed")]
    Io(#[from] std::io::Error),
    /// The document is invalid.
    #[error(transparent)]
    Document(Box<DocumentError>),
    /// The reader already reported an error and does not continue after it.
    #[error("the reader stopped at an earlier error")]
    Stopped,
}

impl ReadError {
    /// The rejected document's error, unless the source failed.
    #[must_use]
    pub fn document(&self) -> Option<&DocumentError> {
        match self {
            Self::Document(error) => Some(error),
            Self::Io(_) | Self::Stopped => None,
        }
    }

    /// The specification's code, unless the source failed.
    #[must_use]
    pub fn code(&self) -> Option<ErrorCode> {
        self.document().map(DocumentError::code)
    }
}

impl From<DocumentError> for ReadError {
    fn from(error: DocumentError) -> Self {
        Self::Document(Box::new(error))
    }
}
