//! How the labels of anonymous individuals are written.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// A label masked in canonical text, in the order of that text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Occurrence {
    pub(crate) label: String,
    /// Whether the text around it equals another place's text, so that the
    /// order of the two says nothing about which comes first.
    pub(crate) tied: bool,
}

/// The treatment of labels.
pub(crate) enum Labels {
    /// Write them as they are.
    Keep,
    /// Write `_:` for each and remember which label it was.
    // bounded: the labels of one axiom or header.
    Mask(Vec<Occurrence>),
    /// Write their canonical numbers.
    // bounded: the labels of one axiom or header.
    Number(HashMap<String, u64>),
}

impl Labels {
    /// The number of masked labels so far.
    pub(super) fn masked(&self) -> usize {
        match self {
            Self::Mask(occurrences) => occurrences.len(),
            Self::Keep | Self::Number(_) => 0,
        }
    }
}
