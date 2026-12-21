//! What the specification writes in the place of a label.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A SHA-256 hash. It sorts like its hexadecimal digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct Digest([u8; 32]);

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

/// What stands in the place of a label, after its `_:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Token {
    /// The individual that the line is a note of.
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
