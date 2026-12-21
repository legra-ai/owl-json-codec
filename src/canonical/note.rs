//! Notes, and the order of what is behind them.

use std::fmt;

use super::token::Digest;

/// A string that a member collects. Notes sort like their texts: `+` comes
/// before every digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum NoteText {
    /// `+` and the hash of a part that hangs on the member.
    Part(Digest),
    /// The digest of a settled line.
    Line(Digest),
}

impl NoteText {
    /// No note is longer.
    pub(super) const LEN: usize = 65;
}

impl fmt::Display for NoteText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Part(hash) => write!(f, "+{hash}"),
            Self::Line(hash) => write!(f, "{hash}"),
        }
    }
}

/// An entry in the order of a part.
#[derive(Clone, Copy, Debug)]
pub(super) enum Entry {
    /// A member, followed by all that is behind its notes.
    WithNotes(usize),
    /// Only the member itself. What is behind it has entries of its own.
    Alone(usize),
}

/// A note of a member, with the order of what is behind it.
#[derive(Debug)]
pub(super) struct Note {
    pub(super) text: NoteText,
    pub(super) behind: Box<[Entry]>,
}

/// The hash of a part, with its order.
pub(super) struct Hashed {
    pub(super) hash: Digest,
    pub(super) order: Vec<Entry>,
}
