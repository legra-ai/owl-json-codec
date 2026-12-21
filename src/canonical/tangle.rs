//! A part that has no end and no leaf, so that a beginning must be tried.

use std::{collections::BTreeMap, iter::zip};

use super::{
    folding::Folding,
    note::{Entry, Hashed},
    part::{Next, Part},
    snapshot::Snapshot,
    token::Digest,
};
use crate::WriteError;

/// The tries for one tangle.
pub(super) struct Tangle {
    /// The number of fixed individuals.
    depth: usize,
    members: Vec<usize>,
    /// The state before each try.
    before: Snapshot,
    /// The classes of the members before this tangle.
    classes: Vec<usize>,
    /// The candidates that remain.
    candidates: Vec<usize>,
    current: Option<Try>,
    best: Option<Hashed>,
    /// The number of individuals in the order that a try gives, which is the
    /// same for all.
    ordered: usize,
}

struct Try {
    member: usize,
    /// The parts that remain to be hashed.
    parts: Vec<Vec<usize>>,
}

impl Tangle {
    pub(super) async fn new(
        members: Vec<usize>,
        depth: usize,
        folding: &mut Folding<'_>,
    ) -> Result<Self, WriteError> {
        let before = folding.snapshot(members.clone());
        let mut looks: BTreeMap<Digest, Vec<usize>> = BTreeMap::new();
        let found = folding.looks(&members, before.lines()).await?;
        for (look, &member) in zip(found, &members) {
            looks.entry(look).or_default().push(member);
        }
        let candidates = looks
            .into_values()
            .min_by_key(Vec::len)
            .expect("a tangle has members");
        Ok(Self {
            depth,
            before,
            classes: members
                .iter()
                .map(|&member| folding.classes[member])
                .collect(),
            candidates: folding.distinct(candidates).await?,
            members,
            current: None,
            best: None,
            ordered: 0,
        })
    }

    pub(super) async fn advance(&mut self, folding: &mut Folding<'_>) -> Result<Next, WriteError> {
        loop {
            if let Some(current) = &mut self.current {
                if let Some(members) = current.parts.pop() {
                    return Ok(Next::Hash(Part::new(members, self.depth + 1)));
                }
                let member = current.member;
                self.finish_try(member, folding)?;
            } else if let Some(member) = self.candidates.pop() {
                let lines: Vec<usize> = folding.open_lines(member).collect();
                folding.fix(member, self.depth, &lines)?;
                self.current = Some(Try {
                    member,
                    parts: folding.parts(&self.members).await?,
                });
            } else {
                for (&member, &class) in self.members.iter().zip(&self.classes) {
                    folding.classes[member] = class;
                }
                folding.settle_all(&self.before);
                let best = self.best.take().expect("a tangle has a candidate");
                return Ok(Next::Done(best));
            }
        }
    }

    pub(super) fn receive(&mut self, folding: &mut Folding<'_>, part: Hashed) {
        let current = self.current.as_ref().expect("a part belongs to a try");
        folding.hang(current.member, part);
    }

    fn finish_try(&mut self, member: usize, folding: &mut Folding<'_>) -> Result<(), WriteError> {
        let Hashed { hash, order } = folding.hash(member)?;
        if self.best.as_ref().is_none_or(|best| hash < best.hash) {
            // The next try changes the notes, so the order is written out now.
            let order = folding.expand(&order);
            self.ordered = order.len();
            self.best = Some(Hashed {
                hash,
                order: order.into_iter().map(Entry::Alone).collect(),
            });
        }
        // Which tries give a new least result depends on their order.
        folding.work.charge(self.ordered * size_of::<Entry>())?;
        self.current = None;
        folding.restore(&self.before)
    }
}
