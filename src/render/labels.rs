//! What the renderer remembers about the labels of anonymous individuals.

use std::ops::Range;

/// A label and the offset of its first byte after `_:` in the text.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    pub(crate) label: String,
    pub(crate) at: usize,
}

/// The labels of one axiom or header, and the sets that they are part of.
#[derive(Debug, Default)]
pub(crate) struct Collected {
    /// In the order of the text.
    // bounded: the labels of one axiom or header.
    pub(crate) found: Vec<Found>,
    /// The elements of each set with a label in it. Another label can change
    /// their order. A set comes after the sets inside it.
    // bounded: the operands of one axiom or header.
    pub(crate) sets: Vec<Vec<Range<usize>>>,
}

impl Collected {
    /// Move everything that is from `mark` on out of the way, to put it back
    /// in another order.
    pub(super) fn split_off(&mut self, mark: Mark) -> Self {
        Self {
            found: self.found.split_off(mark.found),
            sets: self.sets.split_off(mark.sets),
        }
    }

    pub(super) fn mark(&self) -> Mark {
        Mark {
            found: self.found.len(),
            sets: self.sets.len(),
        }
    }

    /// Add what `other` has in `part`, for text that was at `from` and is now
    /// at `to`.
    pub(super) fn extend(&mut self, other: &Self, part: &Range<Mark>, from: usize, to: usize) {
        let found = &other.found[part.start.found..part.end.found];
        self.found.extend(found.iter().map(|found| Found {
            label: found.label.clone(),
            at: found.at - from + to,
        }));
        let sets = &other.sets[part.start.sets..part.end.sets];
        let moved = |element: &Range<usize>| element.start - from + to..element.end - from + to;
        self.sets
            .extend(sets.iter().map(|set| set.iter().map(moved).collect()));
    }
}

/// How much was collected at some moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mark {
    pub(super) found: usize,
    pub(super) sets: usize,
}

impl Mark {
    /// This mark, counted from `start`.
    pub(super) fn since(self, start: Self) -> Self {
        Self {
            found: self.found - start.found,
            sets: self.sets - start.sets,
        }
    }
}
