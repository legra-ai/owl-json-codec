//! The state of a tangle before each try.

use super::folding::{Folding, Role};
use crate::WriteError;

/// The state of the members and lines of a tangle.
pub(super) struct Snapshot {
    members: Vec<MemberState>,
    /// Each open line with its number of open members.
    lines: Vec<(usize, usize)>,
}

impl Snapshot {
    /// The open lines, in ascending order.
    pub(super) fn lines(&self) -> impl Iterator<Item = usize> {
        self.lines.iter().map(|&(line, _)| line)
    }
}

struct MemberState {
    member: usize,
    degree: usize,
    notes: usize,
}

impl Folding<'_> {
    /// Remember the state of a tangle, of which all `members` are open.
    pub(super) fn snapshot(&self, members: Vec<usize>) -> Snapshot {
        let mut lines: Vec<usize> = members
            .iter()
            .flat_map(|&member| self.open_lines(member))
            .collect();
        lines.sort_unstable();
        lines.dedup();
        Snapshot {
            lines: lines
                .into_iter()
                .map(|line| (line, self.counts[line]))
                .collect(),
            members: members
                .into_iter()
                .map(|member| MemberState {
                    member,
                    degree: self.degrees[member],
                    notes: self.notes[member].len(),
                })
                .collect(),
        }
    }

    /// Settle all lines of a tangle that has its hash.
    pub(super) fn settle_all(&mut self, snapshot: &Snapshot) {
        for &(line, _) in &snapshot.lines {
            self.counts[line] = 0;
        }
    }

    /// Go back to the state before a try.
    pub(super) fn restore(&mut self, snapshot: &Snapshot) -> Result<(), WriteError> {
        self.work
            .charge(snapshot.members.len() + snapshot.lines.len())?;
        for state in &snapshot.members {
            self.roles[state.member] = Role::Open;
            self.degrees[state.member] = state.degree;
            self.notes[state.member].truncate(state.notes);
        }
        for &(line, count) in &snapshot.lines {
            self.counts[line] = count;
        }
        Ok(())
    }
}
