//! What is known about the members of a cluster while it is hashed.

use std::collections::HashMap;

use super::{
    cluster::Cluster,
    filling::Filled,
    hasher::ListHasher,
    note::{Entry, Hashed, Note, NoteText},
    token::{Digest, Token},
    work::Work,
};
use crate::WriteError;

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

/// The roles, notes and open lines of all members.
// bounded: all tables have the size of the cluster.
pub(super) struct Folding<'c> {
    pub(super) cluster: &'c Cluster,
    pub(super) work: &'c mut Work,
    pub(super) roles: Vec<Role>,
    pub(super) notes: Vec<Vec<Note>>,
    /// The order of what is behind the notes of each member, once it has a
    /// hash.
    behind: Vec<Box<[Entry]>>,
    /// How many open lines mention each member.
    pub(super) degrees: Vec<usize>,
    /// How many open members each line mentions, or 0 once it is settled.
    pub(super) counts: Vec<usize>,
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
            behind: vec![Box::default(); cluster.len()],
            degrees: members
                .clone()
                .map(|member| cluster.degree(member))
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
        cluster.lines(member).filter(|&line| self.counts[line] > 1)
    }

    /// An open line that mentions `member` exactly once.
    pub(super) fn open_line_with_one(&self, member: usize) -> Option<usize> {
        let mut lines = self.cluster.lines_with_one(member);
        lines.find(|&line| self.counts[line] > 1)
    }

    /// The open members that `line` mentions.
    pub(super) fn open_members(&self, line: usize) -> impl Iterator<Item = usize> {
        let cluster = self.cluster;
        cluster
            .members(line)
            .filter(|&member| self.roles[member] == Role::Open)
    }

    /// The substituted text of `line`, with the token `open` for open members.
    pub(super) fn fill(
        &self,
        line: usize,
        itself: Option<usize>,
        open: impl Fn(usize) -> Token,
    ) -> Filled {
        self.cluster.fill(line, |member| {
            if Some(member) == itself {
                return Token::Itself;
            }
            match self.roles[member] {
                Role::Fixed(number) => Token::Fixed(number),
                Role::Folded(hash) => Token::Folded(hash),
                Role::Open | Role::Done => open(member),
            }
        })
    }

    /// The note of a line without open members other than `itself`.
    fn note(
        &mut self,
        line: usize,
        itself: Option<usize>,
    ) -> Result<(Digest, Vec<Entry>), WriteError> {
        let filled = self.fill(line, itself, |_| Token::Other);
        self.work.charge(filled.text.len())?;
        let members = filled.labels.into_iter();
        let folded = members
            .filter_map(|label| self.cluster.member(line, label))
            .filter(|&member| matches!(self.roles[member], Role::Folded(_)));
        let behind = folded.map(Entry::WithNotes).collect();
        Ok((ListHasher::text(&filled.text), behind))
    }

    fn add_note(&mut self, member: usize, text: NoteText, behind: Vec<Entry>) {
        let notes = &mut self.notes[member];
        if notes.is_empty() {
            // Most members have one note.
            notes.reserve_exact(1);
        }
        let behind = behind.into();
        notes.push(Note { text, behind });
    }

    /// Make a line with one open member a note of that member.
    pub(super) fn settle(&mut self, line: usize) -> Result<usize, WriteError> {
        debug_assert_eq!(self.counts[line], 1);
        let member = self
            .open_members(line)
            .next()
            .expect("the line has an open member");
        let (hash, behind) = self.note(line, Some(member))?;
        self.add_note(member, NoteText::Line(hash), behind);
        self.degrees[member] -= 1;
        self.counts[line] = 0;
        Ok(member)
    }

    /// The hash of a part that ends with `line`.
    pub(super) fn close(&mut self, line: usize) -> Result<Hashed, WriteError> {
        let (hash, order) = self.note(line, None)?;
        Ok(Hashed { hash, order })
    }

    /// The hash of a part that ends with `member`.
    pub(super) fn hash(&mut self, member: usize) -> Result<Hashed, WriteError> {
        self.work.charge(self.notes_len(member))?;
        let mut notes: Vec<&Note> = self.notes[member].iter().collect();
        notes.sort_unstable_by_key(|note| note.text);
        self.behind[member] = notes
            .iter()
            .flat_map(|note| note.behind.iter().copied())
            .collect();
        Ok(Hashed {
            hash: ListHasher::list(notes.iter().map(|note| note.text)),
            order: vec![Entry::WithNotes(member)],
        })
    }

    /// The bytes of the notes of `member`.
    pub(super) fn notes_len(&self, member: usize) -> usize {
        self.notes[member].len() * NoteText::LEN
    }

    /// The look of each of the open `members`: its notes with the views that
    /// it has of its open lines. `lines` are those of all members.
    pub(super) async fn looks(
        &mut self,
        members: &[usize],
        lines: impl Iterator<Item = usize>,
    ) -> Result<Vec<Digest>, WriteError> {
        // bounded: a view for each mention of a member of the cluster.
        let mut views: HashMap<usize, Vec<String>> = HashMap::with_capacity(members.len());
        for line in lines {
            let found = self.fill(line, None, |_| Token::Other);
            let found = found.views(self.cluster.width(line));
            self.work.charge(found.work)?;
            for (label, view) in found.views.into_iter().enumerate() {
                let member = self.cluster.member(line, label);
                if let Some(member) = member.filter(|&member| self.is_open(member)) {
                    views.entry(member).or_default().push(view);
                }
            }
            self.work.pause().await;
        }
        let mut looks = Vec::with_capacity(members.len());
        for member in members {
            let mut texts = views.remove(member).unwrap_or_default();
            texts.extend(self.notes[*member].iter().map(|note| note.text.to_string()));
            self.work.charge(texts.iter().map(String::len).sum())?;
            texts.sort_unstable();
            looks.push(ListHasher::list(texts));
            self.work.pause().await;
        }
        Ok(looks)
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
        self.add_note(member, NoteText::Part(part.hash), part.order);
    }

    /// Write out an order in full.
    pub(super) fn expand(&self, order: &[Entry]) -> Vec<usize> {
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
        members
    }
}
