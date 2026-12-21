//! One part, and the rules that are applied to it.

use super::{
    cuts::Leaf,
    folding::{Folding, Hashed, Role},
    tangle::Tangle,
};
use crate::WriteError;

/// A part whose hash is being computed.
pub(super) struct Part {
    /// The number of fixed individuals.
    depth: usize,
    /// The members that were open at the start.
    members: Vec<usize>,
    /// The number of members that are still open.
    open: usize,
    /// Members that may have become ends.
    ends: Vec<usize>,
    /// Members that may have become leaves.
    leaves: Vec<usize>,
    /// The line that is left when no member is open.
    last_line: Option<usize>,
    stage: Stage,
}

enum Stage {
    Folding,
    /// The leaves that remain, and the one that is being hashed.
    Hanging {
        next: Vec<Leaf>,
        current: Option<Leaf>,
    },
    Trying(Box<Tangle>),
}

/// What to do next for a part.
pub(super) enum Next {
    /// Hash this part first, and give the result to [`Part::receive`].
    Hash(Part),
    Done(Hashed),
}

impl Part {
    /// A part with `depth` fixed individuals. All `members` are open.
    pub(super) fn new(members: Vec<usize>, depth: usize) -> Self {
        Self {
            depth,
            open: members.len(),
            ends: members.clone(),
            leaves: members.clone(),
            members,
            last_line: None,
            stage: Stage::Folding,
        }
    }

    /// Work on the part until it needs another one or is done.
    pub(super) async fn advance(&mut self, folding: &mut Folding<'_>) -> Result<Next, WriteError> {
        loop {
            match &mut self.stage {
                Stage::Folding => {
                    if let Some(line) = self.last_line {
                        return Ok(Next::Done(folding.close(line)?));
                    }
                    if self.open == 1 {
                        let mut members = self.members.iter().copied();
                        let last = members.find(|&member| folding.is_open(member));
                        return Ok(Next::Done(folding.hash(last.expect("one member is open"))?));
                    }
                    if self.fold_ends(folding).await? {
                        continue;
                    }
                    let mut next = self.single_leaves(folding).await?;
                    if next.is_empty() {
                        next = folding.leaves(&self.members).await?;
                    }
                    self.stage = if next.is_empty() {
                        let members = self.members.iter().copied();
                        let open = members.filter(|&member| folding.is_open(member)).collect();
                        Stage::Trying(Box::new(Tangle::new(open, self.depth, folding).await?))
                    } else {
                        Stage::Hanging {
                            next,
                            current: None,
                        }
                    };
                }
                Stage::Hanging { next, current } => match next.pop() {
                    Some(leaf) => {
                        let lines = Self::lines_between(&leaf, folding)?;
                        folding.fix(leaf.cut, self.depth, &lines)?;
                        let part = Self::new(leaf.members.clone(), self.depth + 1);
                        *current = Some(leaf);
                        return Ok(Next::Hash(part));
                    }
                    None => self.stage = Stage::Folding,
                },
                Stage::Trying(tangle) => return tangle.advance(folding).await,
            }
        }
    }

    /// Take the result of the part that [`Self::advance`] asked for.
    pub(super) fn receive(&mut self, folding: &mut Folding<'_>, part: Hashed) {
        match &mut self.stage {
            Stage::Hanging { current, .. } => {
                let leaf = current.take().expect("a leaf was hashed");
                for &member in &leaf.members {
                    folding.roles[member] = Role::Done;
                }
                self.open -= leaf.members.len();
                folding.roles[leaf.cut] = Role::Open;
                folding.hang(leaf.cut, part);
                self.ends.push(leaf.cut);
                self.leaves.push(leaf.cut);
            }
            Stage::Trying(tangle) => tangle.receive(folding, part),
            Stage::Folding => unreachable!("folding needs no other part"),
        }
    }

    /// Fold all ends into their lines. `false` if there is none.
    async fn fold_ends(&mut self, folding: &mut Folding<'_>) -> Result<bool, WriteError> {
        self.ends.sort_unstable();
        self.ends.dedup();
        let mut ends = Vec::new();
        for member in std::mem::take(&mut self.ends) {
            if !folding.is_open(member) || folding.degree(member) != 1 {
                continue;
            }
            folding
                .work
                .charge(folding.cluster.mentions(member).len())?;
            let line = folding.open_lines(member).next();
            let line = line.expect("the member has an open line");
            if folding.cluster.occurs_once(line, member) {
                ends.push((member, folding.hash(member)?.hash, line));
                folding.work.pause().await;
            }
        }
        self.open -= ends.len();
        for &(member, hash, line) in &ends {
            folding.fold(member, hash, line);
        }
        let found = !ends.is_empty();
        let mut lines: Vec<usize> = ends.into_iter().map(|(_, _, line)| line).collect();
        lines.sort_unstable();
        lines.dedup();
        for line in lines {
            match folding.count(line) {
                0 => self.last_line = Some(line),
                1 => {
                    folding.work.pause().await;
                    let member = folding.settle(line)?;
                    self.ends.push(member);
                    self.leaves.push(member);
                }
                2 => self.leaves.extend(folding.open_members(line)),
                _ => {}
            }
        }
        Ok(found)
    }

    /// The leaves with one member.
    async fn single_leaves(&mut self, folding: &mut Folding<'_>) -> Result<Vec<Leaf>, WriteError> {
        if self.open == 2 {
            return Ok(Vec::new());
        }
        self.leaves.sort_unstable();
        self.leaves.dedup();
        let mut found = Vec::new();
        for member in std::mem::take(&mut self.leaves) {
            folding.work.pause().await;
            if folding.is_open(member)
                && let Some(cut) = folding.only_neighbour(member)?
            {
                found.push(Leaf {
                    cut,
                    members: vec![member],
                });
            }
        }
        Ok(found)
    }

    /// The open lines that connect a leaf to its cut.
    fn lines_between(leaf: &Leaf, folding: &mut Folding<'_>) -> Result<Vec<usize>, WriteError> {
        let mut lines: Vec<usize> = leaf
            .members
            .iter()
            .flat_map(|&member| folding.open_lines(member))
            .collect();
        lines.sort_unstable();
        lines.dedup();
        folding.work.charge(lines.len())?;
        lines.retain(|&line| folding.open_members(line).any(|member| member == leaf.cut));
        Ok(lines)
    }
}
