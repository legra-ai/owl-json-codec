//! A line without its labels.

use std::{collections::HashMap, mem::size_of, ops::Range};

use serde::{Deserialize, Serialize};

use crate::render::Collected;

/// The canonical text of a header or axiom with nothing in the place of each
/// label: only `_:` is left. So its length does not depend on the labels.
///
/// The labels have numbers, in the order in which they first occur.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(super) struct Template {
    pub(super) text: String,
    /// Every place of a label, in the order of the text.
    // bounded: the places of the labels in one axiom or header.
    pub(super) spots: Vec<Spot>,
    /// The elements of each set with a label in it, in the order in which the
    /// sets start. The label is part of the sort key.
    // bounded: the operands of one axiom or header.
    pub(super) sets: Vec<Vec<Range<usize>>>,
}

/// Where a label belongs in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(super) struct Spot {
    /// The offset after `_:`.
    pub(super) at: usize,
    /// The number of the label.
    pub(super) label: usize,
}

impl Template {
    /// Take the labels out of `text`. Returns them in the order of their
    /// numbers.
    pub(super) fn new(text: &str, collected: Collected) -> (Self, Vec<String>) {
        let Collected { found, mut sets } = collected;
        // bounded: the labels of one axiom or header.
        let mut numbers: HashMap<&str, usize> = HashMap::with_capacity(found.len());
        let mut labels = Vec::new();
        let mut spots = Vec::with_capacity(found.len());
        // The end of each label, and the bytes that are left out up to there.
        let mut ends = Vec::with_capacity(found.len());
        let mut bare = String::with_capacity(text.len());
        let mut copied = 0;
        for found in &found {
            let label = *numbers.entry(&found.label).or_insert_with(|| {
                labels.push(found.label.clone());
                labels.len() - 1
            });
            bare.push_str(&text[copied..found.at]);
            copied = found.at + found.label.len();
            spots.push(Spot {
                at: bare.len(),
                label,
            });
            ends.push((copied, copied - bare.len()));
        }
        bare.push_str(&text[copied..]);
        let moved = |at: usize| match ends.partition_point(|&(end, _)| end <= at) {
            0 => at,
            before => at - ends[before - 1].1,
        };
        for element in sets.iter_mut().flatten() {
            *element = moved(element.start)..moved(element.end);
        }
        sets.sort_unstable_by_key(|elements| elements.first().map(|element| element.start));
        let template = Self {
            text: bare,
            spots,
            sets,
        };
        (template, labels)
    }

    /// The number of different labels.
    pub(super) fn labels(&self) -> usize {
        let last = self.spots.iter().map(|spot| spot.label).max();
        last.map_or(0, |last| last + 1)
    }

    /// The bytes that the template takes in memory.
    pub(super) fn retained(&self) -> usize {
        let elements: usize = self.sets.iter().map(Vec::len).sum();
        size_of::<Self>()
            + self.text.len()
            + self.spots.len() * size_of::<Spot>()
            + self.sets.len() * size_of::<Vec<Range<usize>>>()
            + elements * size_of::<Range<usize>>()
    }

    /// How often each label occurs, by its number.
    pub(super) fn occurrences(&self) -> Vec<usize> {
        let mut counts = vec![0; self.labels()];
        for spot in &self.spots {
            counts[spot.label] += 1;
        }
        counts
    }
}
