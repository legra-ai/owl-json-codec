//! Candidates that can be exchanged.

use std::collections::HashMap;

use super::folding::Folding;
use crate::{WriteError, render::Token};

/// The neighbours of a candidate, without and with the candidate itself.
///
/// Two candidates that can be exchanged agree in the first when no line
/// connects them, and in the second when one does.
struct Neighbours {
    without: u64,
    with: u64,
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
        let mut found: Vec<usize> = Vec::new();
        let mut known = HashMap::new();
        let mut near: HashMap<(bool, u64), Vec<usize>> = HashMap::new();
        'candidates: for candidate in candidates {
            if known.insert(self.classes[candidate], ()).is_some() {
                continue;
            }
            self.work.pause().await;
            let neighbours = self.neighbours(candidate)?;
            let keys = [(false, neighbours.without), (true, neighbours.with)];
            for key in keys {
                for &other in near.get(&key).into_iter().flatten() {
                    self.work.pause().await;
                    if self.can_exchange(candidate, other)? {
                        self.classes[candidate] = self.classes[other];
                        continue 'candidates;
                    }
                }
            }
            for key in keys {
                near.entry(key).or_default().push(candidate);
            }
            found.push(candidate);
        }
        Ok(found)
    }

    fn neighbours(&mut self, member: usize) -> Result<Neighbours, WriteError> {
        let mut others: Vec<usize> = self
            .open_lines(member)
            .flat_map(|line| self.open_members(line))
            .filter(|&other| other != member)
            .collect();
        self.work.charge(size_of::<usize>() * (others.len() + 1))?;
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
    fn can_exchange(&mut self, one: usize, other: usize) -> Result<bool, WriteError> {
        if self.hash(one)?.hash != self.hash(other)?.hash {
            return Ok(false);
        }
        let mut lines: Vec<usize> = self.open_lines(one).chain(self.open_lines(other)).collect();
        lines.sort_unstable();
        lines.dedup();
        let mut before = Vec::with_capacity(lines.len());
        let mut after = Vec::with_capacity(lines.len());
        for line in lines {
            before.push(self.text(line, None, Token::Member)?.0);
            let exchanged = |member| {
                Token::Member(match member {
                    _ if member == one => other,
                    _ if member == other => one,
                    _ => member,
                })
            };
            after.push(self.text(line, None, exchanged)?.0);
        }
        before.sort_unstable();
        after.sort_unstable();
        Ok(before == after)
    }
}
