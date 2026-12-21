//! How the labels of anonymous individuals are written.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A SHA-256 hash. It sorts like its hexadecimal digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Digest([u8; 32]);

impl From<[u8; 32]> for Digest {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut text = [0; 64];
        for (pair, byte) in text.as_chunks_mut::<2>().0.iter_mut().zip(self.0) {
            *pair = [
                DIGITS[usize::from(byte >> 4)],
                DIGITS[usize::from(byte & 15)],
            ];
        }
        f.write_str(str::from_utf8(&text).expect("digits are ASCII"))
    }
}

/// What the specification writes in the place of a label, after its `_:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    /// The individual that is being hashed.
    Itself,
    /// Any other individual without a token of its own.
    Other,
    /// An individual with a canonical label.
    Canonical(u64),
    /// An individual that is fixed while a part is hashed.
    Fixed(usize),
    /// An individual that was folded into the line, by its hash.
    Folded(Digest),
    /// An individual by its number in this program. The specification has no
    /// such token: it is only for comparing lines, never for hashing.
    Member(usize),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Itself => f.write_str("a"),
            Self::Other => f.write_str("z"),
            Self::Canonical(number) => write!(f, "b{number}"),
            Self::Fixed(number) => write!(f, "p{number}"),
            Self::Folded(digest) => write!(f, "h{digest}"),
            Self::Member(number) => write!(f, "m{number}"),
        }
    }
}

/// A label and the offset of its first byte after `_:` in the text.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    pub(crate) label: String,
    pub(crate) at: usize,
}

/// The labels of one axiom or header.
#[derive(Debug, Default)]
pub(crate) struct Collected {
    // bounded: the labels of one axiom or header.
    pub(crate) found: Vec<Found>,
    /// Whether a label is part of the sort key in a set, so that another
    /// label can change the order of the text.
    pub(crate) in_set: bool,
}

impl Collected {
    pub(super) fn push(&mut self, label: &str, at: usize) {
        self.found.push(Found {
            label: label.to_owned(),
            at,
        });
    }
}

/// The treatment of labels.
pub(crate) enum Labels<'r> {
    /// Write them as they are.
    Keep,
    /// Write them as they are, and remember them.
    Collect(Collected),
    /// Write the token of each label. `labels` is sorted. Sets keep equal
    /// elements, because different labels can have the same token.
    Tokens {
        labels: &'r [String],
        tokens: &'r [Token],
        /// The index of every label that was written, in the order of the
        /// text.
        // bounded: the places of the labels in one axiom or header.
        written: Vec<usize>,
    },
}

impl Labels<'_> {
    /// The number of labels collected or written so far.
    pub(super) fn count(&self) -> usize {
        match self {
            Self::Collect(collected) => collected.found.len(),
            Self::Tokens { written, .. } => written.len(),
            Self::Keep => 0,
        }
    }
}
