//! What is known about the individuals of a line.

use serde::{Deserialize, Serialize};

use super::line::Line;
use crate::{WriteError, render::Token};

/// What is known about one individual.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum State {
    /// It has this canonical number.
    Labelled(u64),
    /// Its first-degree hash belongs to others too.
    Tied {
        /// A number for this individual, without a meaning.
        ordinal: u64,
    },
    /// Its place in the order of its cluster.
    Placed(u64),
}

/// A line with the states of its labels, in their order.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct StatedLine {
    pub(super) number: u64,
    pub(super) line: Line,
    // bounded: the anonymous individuals of one axiom or header.
    pub(super) states: Vec<State>,
}

impl StatedLine {
    pub(super) fn retained(&self) -> usize {
        size_of::<Self>() + self.line.retained() + self.states.len() * size_of::<State>()
    }

    /// The ordinals of the tied individuals.
    pub(super) fn tied(&self) -> impl Iterator<Item = u64> {
        self.states.iter().filter_map(|state| match state {
            State::Tied { ordinal } => Some(*ordinal),
            State::Labelled(_) | State::Placed(_) => None,
        })
    }

    /// The final text, when the numbers of its cluster start at `base`.
    pub(super) fn finish(self, base: u64) -> Result<String, WriteError> {
        let tokens = self.tokens(base);
        self.line.open(self.number)?.with(&tokens)
    }

    /// The final labels, when the numbers of the cluster start at `base`.
    fn tokens(&self, base: u64) -> Vec<Token> {
        self.states
            .iter()
            .map(|state| match state {
                State::Labelled(number) => Token::Canonical(*number),
                State::Placed(place) => Token::Canonical(base + place),
                State::Tied { .. } => unreachable!("every cluster is ordered before"),
            })
            .collect()
    }
}
