//! What is known about the members of a cluster while it is hashed.

use super::{cluster::Cluster, hasher::ListHasher, work::Work};
use crate::{
    WriteError,
    render::{Digest, Token},
};

/// The role of a member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Open,
    /// Fixed as the individual with this number.
    Fixed(usize),
    /// Folded into a line, with its hash.
    Folded(Digest),
    /// Accounted for by a part that is finished.
    Done,
}

/// An entry in the order of a part.
#[derive(Clone, Copy, Debug)]
pub(super) enum Entry {
    /// A member, followed by all that is behind its notes.
    WithNotes(usize),
    /// Only the member itself. What is behind it has entries of its own.
    Alone(usize),
}

/// A note of a member, with the order of what is behind it.
struct Note {
    text: String,
    behind: Vec<Entry>,
}

/// The hash of a part, with its order.
pub(super) struct Hashed {
    pub(super) hash: Digest,
    pub(super) order: Vec<Entry>,
}

/// The roles, notes and open lines of all members.
// bounded: all tables have the size of the cluster.
pub(super) struct Folding<'c> {
    pub(super) cluster: &'c Cluster,
    pub(super) work: &'c mut Work,
    pub(super) roles: Vec<Role>,
    notes: Vec<Vec<Note>>,
    /// The order of what is behind the notes of each member, once it has a
    /// hash.
    behind: Vec<Vec<Entry>>,
    /// How many open lines mention each member.
    degrees: Vec<usize>,
    /// How many open members each line mentions, or 0 once it is settled.
    counts: Vec<usize>,
    /// Members with an equal class can be exchanged. See
    /// [`Tangle`](super::tangle::Tangle).
    pub(super) classes: Vec<usize>,
}

impl<'c> Folding<'c> {
    pub(super) async fn new(cluster: &'c Cluster, work: &'c mut Work) -> Result<Self, WriteError> {
        let members = 0..cluster.len();
        let mut folding = Self {
            cluster,
            work,
            roles: vec![Role::Open; cluster.len()],
            notes: members.clone().map(|_| Vec::new()).collect(),
            behind: vec![Vec::new(); cluster.len()],
            degrees: members
                .clone()
                .map(|member| cluster.mentions(member).len())
                .collect(),
            counts: (0..cluster.line_count())
                .map(|line| cluster.members(line).count())
                .collect(),
            classes: members.collect(),
        };
        for line in 0..cluster.line_count() {
            if folding.counts[line] == 1 {
                folding.settle(line)?;
                folding.work.pause().await;
            }
        }
        Ok(folding)
    }

    pub(super) fn is_open(&self, member: usize) -> bool {
        self.roles[member] == Role::Open
    }

    pub(super) fn degree(&self, member: usize) -> usize {
        self.degrees[member]
    }

    pub(super) fn count(&self, line: usize) -> usize {
        self.counts[line]
    }

    /// The open lines that mention `member`.
    pub(super) fn open_lines(&self, member: usize) -> impl Iterator<Item = usize> {
        let cluster = self.cluster;
        cluster
            .mentions(member)
            .iter()
            .copied()
            .filter(|&line| self.counts[line] > 1)
    }

    /// The open members that `line` mentions.
    pub(super) fn open_members(&self, line: usize) -> impl Iterator<Item = usize> {
        let cluster = self.cluster;
        cluster
            .members(line)
            .filter(|&member| self.roles[member] == Role::Open)
    }

    /// The substituted text of `line`, and the members in it.
    pub(super) fn text(
        &mut self,
        line: usize,
        itself: Option<usize>,
        open: impl Fn(usize) -> Token,
    ) -> Result<(String, Vec<usize>), WriteError> {
        let roles = &self.roles;
        self.cluster.text(line, self.work, |member| {
            if Some(member) == itself {
                return Token::Itself;
            }
            match roles[member] {
                Role::Fixed(number) => Token::Fixed(number),
                Role::Folded(hash) => Token::Folded(hash),
                Role::Open | Role::Done => open(member),
            }
        })
    }

    /// The note of a line without open members other than `itself`.
    fn note(&mut self, line: usize, itself: Option<usize>) -> Result<Note, WriteError> {
        let (text, members) = self.text(line, itself, |_| Token::Other)?;
        let behind = members
            .into_iter()
            .filter(|&member| matches!(self.roles[member], Role::Folded(_)))
            .map(Entry::WithNotes)
            .collect();
        Ok(Note { text, behind })
    }

    /// Make a line with one open member a note of that member.
    pub(super) fn settle(&mut self, line: usize) -> Result<usize, WriteError> {
        debug_assert_eq!(self.counts[line], 1);
        let member = self
            .open_members(line)
            .next()
            .expect("the line has an open member");
        let note = self.note(line, Some(member))?;
        self.notes[member].push(note);
        self.degrees[member] -= 1;
        self.counts[line] = 0;
        Ok(member)
    }

    /// The hash of a part that ends with `line`.
    pub(super) fn close(&mut self, line: usize) -> Result<Hashed, WriteError> {
        let Note { text, behind } = self.note(line, None)?;
        Ok(Hashed {
            hash: ListHasher::sorted(vec![&text]),
            order: behind,
        })
    }

    /// The hash of a part that ends with `member`.
    pub(super) fn hash(&mut self, member: usize) -> Result<Hashed, WriteError> {
        let mut notes: Vec<&Note> = self.notes[member].iter().collect();
        self.work
            .charge(notes.iter().map(|note| note.text.len()).sum())?;
        notes.sort_unstable_by(|left, right| left.text.cmp(&right.text));
        self.behind[member] = notes
            .iter()
            .flat_map(|note| note.behind.iter().copied())
            .collect();
        Ok(Hashed {
            hash: ListHasher::sorted(notes.iter().map(|note| note.text.as_str()).collect()),
            order: vec![Entry::WithNotes(member)],
        })
    }

    /// Hash `member` with the texts of its open lines, in which the other open
    /// members look alike.
    pub(super) fn look(&mut self, member: usize) -> Result<Digest, WriteError> {
        let mut lines = Vec::with_capacity(self.degrees[member]);
        for line in self.open_lines(member).collect::<Vec<_>>() {
            lines.push(self.text(line, Some(member), |_| Token::Other)?.0);
        }
        let notes = self.notes[member].iter().map(|note| note.text.as_str());
        let texts: Vec<&str> = notes.chain(lines.iter().map(String::as_str)).collect();
        self.work
            .charge(texts.iter().map(|text| text.len()).sum())?;
        Ok(ListHasher::sorted(texts))
    }

    /// Fold `member`, whose hash is known, into `line`.
    pub(super) fn fold(&mut self, member: usize, hash: Digest, line: usize) {
        self.roles[member] = Role::Folded(hash);
        self.degrees[member] -= 1;
        self.counts[line] -= 1;
    }

    /// Fix `member` as number `depth` for the open `lines`, and settle those
    /// with only one open member left.
    pub(super) fn fix(
        &mut self,
        member: usize,
        depth: usize,
        lines: &[usize],
    ) -> Result<(), WriteError> {
        self.roles[member] = Role::Fixed(depth);
        self.degrees[member] -= lines.len();
        for &line in lines {
            self.counts[line] -= 1;
            if self.counts[line] == 1 {
                self.settle(line)?;
            }
        }
        Ok(())
    }

    /// Hang a finished part on the member that was fixed for it.
    pub(super) fn hang(&mut self, member: usize, part: Hashed) {
        self.notes[member].push(Note {
            text: format!("+{}", part.hash),
            behind: part.order,
        });
    }

    /// Write out an order in full.
    pub(super) fn expand(&mut self, order: &[Entry]) -> Result<Vec<usize>, WriteError> {
        let mut members = Vec::new();
        let mut next: Vec<Entry> = order.iter().rev().copied().collect();
        while let Some(entry) = next.pop() {
            match entry {
                Entry::WithNotes(member) => {
                    members.push(member);
                    next.extend(self.behind[member].iter().rev());
                }
                Entry::Alone(member) => members.push(member),
            }
        }
        self.work.charge(members.len() * size_of::<Entry>())?;
        Ok(members)
    }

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

/// The state of the members and lines of a tangle.
pub(super) struct Snapshot {
    members: Vec<MemberState>,
    /// Each open line with its number of open members.
    lines: Vec<(usize, usize)>,
}

struct MemberState {
    member: usize,
    degree: usize,
    notes: usize,
}
