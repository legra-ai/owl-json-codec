//! Where in a document an error is.

use std::{fmt, num::NonZeroU64};

/// The place of an error: always its byte offset, and its line number unless
/// the document is known to be in the pretty form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    offset: u64,
    line: Option<NonZeroU64>,
}

impl Position {
    pub(crate) fn in_line(line: NonZeroU64, offset: u64) -> Self {
        Self {
            offset,
            line: Some(line),
        }
    }

    pub(crate) fn at_offset(offset: u64) -> Self {
        Self { offset, line: None }
    }

    /// The byte offset from the start of the document.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// The line number, starting at 1. `None` among the axioms of a pretty
    /// document, where lines have no meaning.
    #[must_use]
    pub fn line(&self) -> Option<NonZeroU64> {
        self.line
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line} (byte {})", self.offset),
            None => write!(f, "byte {}", self.offset),
        }
    }
}
