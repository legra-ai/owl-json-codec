//! What the canonical writer sorts.

use std::mem::size_of;

use serde::{Deserialize, Serialize};

use crate::render::Occurrence;

/// The sort key of an axiom line whose labels are masked. Lines that differ
/// only in their labels stay apart.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct LineKey {
    text: String,
    // bounded: the anonymous individuals of one axiom.
    labels: Vec<String>,
}

/// An axiom line whose labels are masked.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct MaskedLine {
    pub(super) text: String,
    /// The masked labels, in the order of the text.
    // bounded: the anonymous individuals of one axiom.
    pub(super) labels: Vec<Occurrence>,
    /// The axiom with its labels, to write it again once they have numbers.
    /// Empty when the line has no labels and is final already.
    pub(super) source: String,
}

impl MaskedLine {
    pub(super) fn key(&self) -> LineKey {
        LineKey {
            text: self.text.clone(),
            labels: self
                .labels
                .iter()
                .map(|occurrence| occurrence.label.clone())
                .collect(),
        }
    }

    /// The bytes that this line and its key keep in memory.
    pub(super) fn retained(&self) -> usize {
        let labels: usize = self
            .labels
            .iter()
            .map(|found| 2 * found.label.len() + size_of::<Occurrence>() + size_of::<String>())
            .sum();
        size_of::<Self>() + size_of::<LineKey>() + 2 * self.text.len() + self.source.len() + labels
    }

    /// Mark every label as tied: another line has the same text.
    pub(super) fn tie(&mut self) {
        for occurrence in &mut self.labels {
            occurrence.tied = true;
        }
    }
}

/// Where a label occurs: a line that has labels, and the place among them.
/// Line 0 is the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct Place {
    pub(super) line: u64,
    pub(super) index: u64,
}

/// A label at a place.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Labelled {
    pub(super) label: String,
    pub(super) place: Place,
    pub(super) tied: bool,
}

/// A label at a place with its number.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Numbered {
    pub(super) label: String,
    pub(super) place: Place,
    pub(super) number: u64,
}

impl Labelled {
    pub(super) fn retained(&self) -> usize {
        size_of::<Self>() + size_of::<(String, Place)>() + 2 * self.label.len()
    }
}

impl Numbered {
    pub(super) fn retained(&self) -> usize {
        size_of::<Self>() + size_of::<Place>() + self.label.len()
    }
}
