//! One cluster of tied individuals in memory: a part, in the words of the
//! specification, that no line connects to another.

use std::{collections::HashMap, sync::Arc};

use super::{
    filling::Filled,
    states::{State, StatedLine},
    template::Template,
    token::Token,
};

/// The individual behind a label of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Individual {
    /// A member of the cluster.
    Member(usize),
    /// An individual with a canonical number.
    Labelled(u64),
}

/// A line with its individuals, by the numbers of the labels.
struct ClusterLine {
    number: u64,
    /// The index of its template.
    template: usize,
    individuals: Box<[Individual]>,
}

/// A template, and whether each label occurs only once in it.
struct Shared {
    template: Arc<Template>,
    once: Box<[bool]>,
}

/// A line that mentions a member.
#[derive(Clone, Copy, Debug)]
struct Mention {
    line: usize,
    /// The number of the member's label in the line.
    label: usize,
}

/// Tied individuals that lines connect, and all lines that mention them.
// bounded: `CanonicalLimits::cluster_bytes`, checked for every line.
#[derive(Default)]
pub(super) struct Cluster {
    templates: Vec<Shared>,
    /// The templates without sets. Their labels are numbered in the order of
    /// the text, so equal lines but for the labels have equal templates.
    known: HashMap<Arc<Template>, usize>,
    lines: Vec<ClusterLine>,
    /// The member with each ordinal.
    members: HashMap<u64, usize>,
    /// The lines that mention each member, in ascending order.
    mentions: Vec<Vec<Mention>>,
    bytes: usize,
}

impl Cluster {
    /// What a line takes in memory at most, besides its template and its
    /// individuals: its entry here, its count of open members, its note, and
    /// its place in a snapshot.
    const LINE: usize = 160;
    /// What the mention of an individual takes in memory at most: the
    /// entries here and in all tables of a folding.
    const MENTION: usize = 150;

    pub(super) fn push(&mut self, line: StatedLine) {
        let index = self.lines.len();
        let individuals = line.states.iter().enumerate();
        let individuals: Box<[Individual]> = individuals
            .map(|(label, state)| match state {
                State::Labelled(number) => Individual::Labelled(*number),
                State::Tied { ordinal } => {
                    let member = *self.members.entry(*ordinal).or_insert_with(|| {
                        self.mentions.push(Vec::with_capacity(1));
                        self.mentions.len() - 1
                    });
                    self.mentions[member].push(Mention { line: index, label });
                    Individual::Member(member)
                }
                State::Placed(_) => unreachable!("a cluster is ordered once"),
            })
            .collect();
        self.bytes += Self::LINE + Self::MENTION * individuals.len();
        let template = self.share(line.template);
        self.lines.push(ClusterLine {
            number: line.number,
            template,
            individuals,
        });
    }

    /// The index of `template`, which is kept once if it has no sets. How sets
    /// were ordered depends on the labels, so what they share is not counted
    /// on.
    fn share(&mut self, template: Template) -> usize {
        if let Some(&known) = self.known.get(&template) {
            return known;
        }
        let index = self.templates.len();
        self.bytes += 2 * template.retained();
        let once = template.occurrences().into_iter().map(|count| count == 1);
        let once = once.collect();
        let template = Arc::new(template);
        if template.sets.is_empty() {
            self.known.insert(Arc::clone(&template), index);
        }
        self.templates.push(Shared { template, once });
        index
    }

    /// About how much memory the cluster takes, with everything that is needed
    /// to order it. This does not depend on the labels or the order.
    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }

    /// The number of members.
    pub(super) fn len(&self) -> usize {
        self.mentions.len()
    }

    pub(super) fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// The number of lines that mention `member`.
    pub(super) fn degree(&self, member: usize) -> usize {
        self.mentions[member].len()
    }

    /// The lines that mention `member`.
    pub(super) fn lines(&self, member: usize) -> impl Iterator<Item = usize> {
        self.mentions[member].iter().map(|mention| mention.line)
    }

    /// The lines that mention `member` exactly once.
    pub(super) fn lines_with_one(&self, member: usize) -> impl Iterator<Item = usize> {
        self.mentions[member]
            .iter()
            .filter(|mention| {
                let line = &self.lines[mention.line];
                self.templates[line.template].once[mention.label]
            })
            .map(|mention| mention.line)
    }

    /// The members that `line` mentions.
    pub(super) fn members(&self, line: usize) -> impl Iterator<Item = usize> {
        let individuals = self.lines[line].individuals.iter();
        individuals.filter_map(|individual| individual.member())
    }

    /// The number of different individuals that `line` mentions.
    pub(super) fn width(&self, line: usize) -> usize {
        self.lines[line].individuals.len()
    }

    /// The member with number `label` in `line`.
    pub(super) fn member(&self, line: usize, label: usize) -> Option<usize> {
        self.lines[line].individuals[label].member()
    }

    /// The bytes of `line` without its labels.
    pub(super) fn text_len(&self, line: usize) -> usize {
        self.templates[self.lines[line].template]
            .template
            .text
            .len()
    }

    /// The substituted text of `line`, with `token` for each member.
    pub(super) fn fill(&self, line: usize, token: impl Fn(usize) -> Token) -> Filled {
        let line = &self.lines[line];
        let tokens = line.individuals.iter().map(|individual| match individual {
            Individual::Member(member) => token(*member),
            Individual::Labelled(number) => Token::Canonical(*number),
        });
        let tokens: Vec<Token> = tokens.collect();
        self.templates[line.template].template.fill(&tokens)
    }

    /// The lines again, with the place of each member in `order`.
    pub(super) fn placed(self, order: &[usize]) -> impl Iterator<Item = StatedLine> {
        let mut places = vec![0; order.len()];
        for (place, &member) in order.iter().enumerate() {
            places[member] = place as u64;
        }
        let templates = self.templates;
        self.lines.into_iter().map(move |line| StatedLine {
            number: line.number,
            template: Template::clone(&templates[line.template].template),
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

impl Individual {
    fn member(self) -> Option<usize> {
        match self {
            Self::Member(member) => Some(member),
            Self::Labelled(_) => None,
        }
    }
}
