//! Candidates that can be exchanged.

use std::collections::{HashMap, HashSet};

use super::{folding::Folding, note::NoteText, token::Token};
use crate::WriteError;

/// The neighbours of a candidate, without and with the candidate itself.
///
/// Two candidates that can be exchanged agree in the first when no line
/// connects them, and in the second when one does.
struct Neighbours {
    without: u64,
    with: u64,
}

/// Candidates that agree in their neighbours without themselves, or in those
/// with themselves. A candidate never shares the one with some and the other
/// with others, so every candidate is in one block.
#[derive(Default)]
struct Block {
    /// One candidate of each kind, with the bytes to compare for it.
    kinds: Vec<(usize, usize)>,
    /// The bytes to compare for all members together.
    bytes: usize,
    members: usize,
    /// What was charged so far.
    charged: usize,
}

impl Folding<'_> {
    /// One of each kind of `candidates`, which look alike.
    ///
    /// Candidates whose exchange leaves the open lines in place give the same
    /// result, so one of them is enough. This changes the time, never the
    /// result. What is found stays true while more individuals are fixed, so
    /// it is remembered in `classes`.
    pub(super) async fn distinct(
        &mut self,
        candidates: Vec<usize>,
    ) -> Result<Vec<usize>, WriteError> {
        let mut known = HashSet::new();
        // bounded: the members of one part.
        let mut blocks: Vec<Block> = Vec::new();
        let mut near: HashMap<(bool, u64), usize> = HashMap::new();
        for candidate in candidates {
            if !known.insert(self.classes[candidate]) {
                continue;
            }
            self.work.pause().await;
            let bytes = self.bytes_to_compare(candidate);
            let neighbours = self.neighbours(candidate)?;
            let keys = [(false, neighbours.without), (true, neighbours.with)];
            let block = keys.iter().find_map(|key| near.get(key).copied());
            let block = block.unwrap_or_else(|| {
                blocks.push(Block::default());
                blocks.len() - 1
            });
            for key in keys {
                near.insert(key, block);
            }
            let block = &mut blocks[block];
            block.bytes += bytes;
            block.members += 1;
            let mut equal = None;
            for &(other, more) in &block.kinds {
                self.work.pause().await;
                self.work.charge(bytes + more)?;
                block.charged += bytes + more;
                if self.can_exchange(candidate, other) {
                    equal = Some(other);
                    break;
                }
            }
            match equal {
                Some(other) => self.classes[candidate] = self.classes[other],
                None => block.kinds.push((candidate, bytes)),
            }
        }
        for block in &blocks {
            self.work.charge(block.total() - block.charged)?;
        }
        let kinds = blocks.into_iter().flat_map(|block| block.kinds);
        Ok(kinds.map(|(candidate, _)| candidate).collect())
    }

    /// The bytes of the open lines and notes of `member`, once before and once
    /// after an exchange.
    fn bytes_to_compare(&self, member: usize) -> usize {
        let lines = self.open_lines(member);
        let lines: usize = lines.map(|line| self.cluster.text_len(line)).sum();
        2 * (lines + self.notes_len(member))
    }

    fn neighbours(&mut self, member: usize) -> Result<Neighbours, WriteError> {
        let lines = self.open_lines(member);
        let steps: usize = lines.map(|line| self.cluster.width(line)).sum();
        self.work
            .charge(size_of::<usize>() * (steps + self.cluster.degree(member)))?;
        let mut others: Vec<usize> = self
            .open_lines(member)
            .flat_map(|line| self.open_members(line))
            .filter(|&other| other != member)
            .collect();
        others.sort_unstable();
        others.dedup();
        let without = others.into_iter().map(Self::mix).fold(0, u64::wrapping_add);
        Ok(Neighbours {
            without,
            with: without.wrapping_add(Self::mix(member)),
        })
    }

    /// Spread the bits of a member's number, so that sums rarely agree.
    fn mix(member: usize) -> u64 {
        let mixed = (member as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (mixed ^ (mixed >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93)
    }

    /// Whether the open lines stay the same when two members with equal looks
    /// are exchanged, and everything that hangs off them is alike.
    fn can_exchange(&self, one: usize, other: usize) -> bool {
        if self.sorted_notes(one) != self.sorted_notes(other) {
            return false;
        }
        let mut lines: Vec<usize> = self.open_lines(one).chain(self.open_lines(other)).collect();
        lines.sort_unstable();
        lines.dedup();
        let exchanged = |member| {
            Token::Member(match member {
                _ if member == one => other,
                _ if member == other => one,
                _ => member,
            })
        };
        let mut before = Vec::with_capacity(lines.len());
        let mut after = Vec::with_capacity(lines.len());
        for line in lines {
            before.push(self.fill(line, None, Token::Member).text);
            after.push(self.fill(line, None, exchanged).text);
        }
        before.sort_unstable();
        after.sort_unstable();
        before == after
    }

    fn sorted_notes(&self, member: usize) -> Vec<NoteText> {
        let mut notes: Vec<NoteText> = self.notes[member].iter().map(|note| note.text).collect();
        notes.sort_unstable();
        notes
    }
}

impl Block {
    /// The bytes to compare every member with every kind. Fewer are compared,
    /// and how many depends on which member of a kind comes first.
    fn total(&self) -> usize {
        let kinds: usize = self.kinds.iter().map(|&(_, bytes)| bytes).sum();
        self.bytes * self.kinds.len() + self.members * kinds
    }
}
