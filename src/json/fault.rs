//! An error inside one piece of text, before it has a document position.

use crate::{ErrorKind, PathSegment};

/// What is wrong at a byte offset of the text being parsed.
#[derive(Debug)]
pub(crate) struct Fault {
    pub(crate) offset: usize,
    pub(crate) kind: ErrorKind,
    /// The path to the offending value, innermost step first.
    // bounded: at most two steps per nesting level, which is limited.
    pub(crate) path: Vec<PathSegment>,
}

/// A parse result. The fault is boxed, so that success stays small.
pub(crate) type Parsed<T> = Result<T, Box<Fault>>;

impl Fault {
    pub(crate) fn new(offset: usize, kind: impl Into<ErrorKind>) -> Box<Self> {
        Box::new(Self {
            offset,
            kind: kind.into(),
            path: Vec::new(),
        })
    }
}

/// Add the enclosing path while a fault travels outwards.
pub(crate) trait WithinPath: Sized {
    /// The fault is inside the element at `index`.
    fn at_index(self, index: usize) -> Self;
    /// The fault is inside the member `name`.
    fn at_member(self, name: &str) -> Self;
}

impl<T> WithinPath for Parsed<T> {
    fn at_index(self, index: usize) -> Self {
        self.map_err(|mut fault| {
            fault.path.push(PathSegment::Index(index));
            fault
        })
    }

    fn at_member(self, name: &str) -> Self {
        self.map_err(|mut fault| {
            fault.path.push(PathSegment::Member(name.into()));
            fault
        })
    }
}
