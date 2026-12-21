//! A part that has no end and no leaf, so that a beginning must be tried.

use std::collections::BTreeMap;

use super::{
    folding::{Entry, Folding, Hashed, Snapshot},
    part::{Next, Part},
};
use crate::{WriteError, render::Digest};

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
        let mut looks: BTreeMap<Digest, Vec<usize>> = BTreeMap::new();
        for &member in &members {
            looks.entry(folding.look(member)?).or_default().push(member);
            folding.work.pause().await;
        }
        let candidates = looks
            .into_values()
            .min_by_key(Vec::len)
            .expect("a tangle has members");
        Ok(Self {
            depth,
            before: folding.snapshot(members.clone()),
            classes: members
                .iter()
                .map(|&member| folding.classes[member])
                .collect(),
            candidates: folding.distinct(candidates).await?,
            members,
            current: None,
            best: None,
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
            let order = folding.expand(&order)?;
            self.best = Some(Hashed {
                hash,
                order: order.into_iter().map(Entry::Alone).collect(),
            });
        }
        self.current = None;
        folding.restore(&self.before)
    }
}
