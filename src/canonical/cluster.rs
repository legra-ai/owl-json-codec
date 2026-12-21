//! One cluster of tied individuals in memory: a part, in the words of the
//! specification, that no line connects to another.

use std::collections::HashMap;

use super::{
    line::Sentence,
    states::{State, StatedLine},
    work::Work,
};
use crate::{WriteError, render::Token};

/// The individual behind a label of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Individual {
    /// A member of the cluster.
    Member(usize),
    /// An individual with a canonical number.
    Labelled(u64),
}

/// A line with its individuals, in the order of its labels.
struct ClusterLine {
    number: u64,
    sentence: Sentence,
    individuals: Vec<Individual>,
    /// Whether each individual occurs only once.
    single: Vec<bool>,
}

/// Tied individuals that lines connect, and all lines that mention them.
// bounded: `CanonicalLimits::cluster_bytes`, checked while it is read.
pub(super) struct Cluster {
    lines: Vec<ClusterLine>,
    /// The lines that mention each member, in ascending order.
    mentions: Vec<Vec<usize>>,
}

impl ClusterLine {
    fn new(
        line: StatedLine,
        individuals: Vec<Individual>,
        work: &mut Work,
    ) -> Result<Self, WriteError> {
        work.charge(line.line.text.len())?;
        let sentence = line.line.open(line.number)?;
        let mut places = vec![0; individuals.len()];
        for label in sentence
            .with_places(&vec![Token::Other; individuals.len()])?
            .1
        {
            places[label] += 1;
        }
        Ok(Self {
            number: line.number,
            sentence,
            individuals,
            single: places.into_iter().map(|places| places == 1).collect(),
        })
    }
}

impl Cluster {
    pub(super) async fn new(stated: Vec<StatedLine>, work: &mut Work) -> Result<Self, WriteError> {
        let mut members = HashMap::new();
        let mut mentions: Vec<Vec<usize>> = Vec::new();
        let mut lines = Vec::with_capacity(stated.len());
        for line in stated {
            let individuals = line
                .states
                .iter()
                .map(|state| match state {
                    State::Labelled(number) => Individual::Labelled(*number),
                    State::Tied { ordinal } => {
                        let member = *members.entry(*ordinal).or_insert_with(|| {
                            mentions.push(Vec::new());
                            mentions.len() - 1
                        });
                        mentions[member].push(lines.len());
                        Individual::Member(member)
                    }
                    State::Placed(_) => unreachable!("a cluster is ordered once"),
                })
                .collect();
            lines.push(ClusterLine::new(line, individuals, work)?);
            work.pause().await;
        }
        Ok(Self { lines, mentions })
    }

    /// The number of members.
    pub(super) fn len(&self) -> usize {
        self.mentions.len()
    }

    pub(super) fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// The lines that mention `member`.
    pub(super) fn mentions(&self, member: usize) -> &[usize] {
        &self.mentions[member]
    }

    /// The members that `line` mentions.
    pub(super) fn members(&self, line: usize) -> impl Iterator<Item = usize> {
        self.lines[line]
            .individuals
            .iter()
            .filter_map(|individual| match individual {
                Individual::Member(member) => Some(*member),
                Individual::Labelled(_) => None,
            })
    }

    /// Whether `member` occurs exactly once in `line`.
    pub(super) fn occurs_once(&self, line: usize, member: usize) -> bool {
        let line = &self.lines[line];
        line.individuals
            .iter()
            .position(|&individual| individual == Individual::Member(member))
            .is_some_and(|index| line.single[index])
    }

    /// The substituted text of `line`, with `token` for each member, and the
    /// members in the order of the text.
    pub(super) fn text(
        &self,
        line: usize,
        work: &mut Work,
        token: impl Fn(usize) -> Token,
    ) -> Result<(String, Vec<usize>), WriteError> {
        let line = &self.lines[line];
        let tokens: Vec<Token> = line
            .individuals
            .iter()
            .map(|individual| match individual {
                Individual::Member(member) => token(*member),
                Individual::Labelled(number) => Token::Canonical(*number),
            })
            .collect();
        let (text, places) = line.sentence.with_places(&tokens)?;
        work.charge(text.len())?;
        let members = places
            .into_iter()
            .filter_map(|label| match line.individuals[label] {
                Individual::Member(member) => Some(member),
                Individual::Labelled(_) => None,
            })
            .collect();
        Ok((text, members))
    }

    /// The lines again, with the place of each member in `order`.
    pub(super) fn placed(self, order: &[usize]) -> impl Iterator<Item = StatedLine> {
        let mut places = vec![0; order.len()];
        for (place, &member) in order.iter().enumerate() {
            places[member] = place as u64;
        }
        self.lines.into_iter().map(move |line| StatedLine {
            number: line.number,
            line: line.sentence.into_line(),
            states: line
                .individuals
                .iter()
                .map(|individual| match individual {
                    Individual::Member(member) => State::Placed(places[*member]),
                    Individual::Labelled(number) => State::Labelled(*number),
                })
                .collect(),
        })
    }
}
