//! The first pass over a header: which members it has, and valid JSON.

use std::ops::Range;

use crate::{
    ErrorKind, GraphFault, JsonFault,
    json::{Cursor, Fault, Parsed, WithinPath},
    parse::parser::{ANNOTATIONS, GRAPH},
};

/// A header member, in the order in which the specification lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeaderMember {
    Version,
    Extensions,
    Prefixes,
    Ontology,
    OntologyVersion,
    Imports,
    Annotations,
}

impl HeaderMember {
    const ALL: [Self; 7] = [
        Self::Version,
        Self::Extensions,
        Self::Prefixes,
        Self::Ontology,
        Self::OntologyVersion,
        Self::Imports,
        Self::Annotations,
    ];

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Version => "owlJson",
            Self::Extensions => "extensions",
            Self::Prefixes => "prefixes",
            Self::Ontology => "ontology",
            Self::OntologyVersion => "version",
            Self::Imports => "imports",
            Self::Annotations => ANNOTATIONS,
        }
    }

    pub(super) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|member| member.name() == name)
    }
}

/// The members found by the first pass over a header.
#[derive(Default)]
pub(super) struct Outline {
    /// Each member with the offset of its name and the range of its value,
    /// in document order.
    // bounded: at most one entry per `HeaderMember`.
    pub(super) members: Vec<(HeaderMember, usize, Range<usize>)>,
    /// The first error in the text that the pass found.
    pub(super) fault: Option<Box<Fault>>,
    /// Whether an error ended the pass early, so that a member that was not
    /// found may still follow.
    pub(super) cut_short: bool,
}

impl Outline {
    /// Find the members and check the JSON syntax of the whole object.
    pub(super) fn read(cursor: &mut Cursor<'_>) -> Parsed<Self> {
        let mut outline = Self::default();
        cursor.enter()?;
        let mut first = true;
        loop {
            match outline.member(cursor, first) {
                Ok(true) => first = false,
                Ok(false) => return Ok(outline),
                Err(fault) => {
                    outline.cut_short = true;
                    outline.record(fault);
                    return Ok(outline);
                }
            }
        }
    }

    fn member(&mut self, cursor: &mut Cursor<'_>, first: bool) -> Parsed<bool> {
        let Some(name) = cursor.next_member(first)? else {
            return Ok(false);
        };
        let member = HeaderMember::from_name(&name.name);
        match member {
            Some(member) if self.value(member).is_some() => {
                let fault = JsonFault::DuplicateMember(name.name.into());
                return Err(Fault::new(name.at, fault));
            }
            Some(_) => {}
            None if &*name.name == GRAPH => {
                self.record(Fault::new(name.at, GraphFault::NotAnAxiom));
            }
            None => self.record(Fault::new(
                name.at,
                ErrorKind::UnexpectedMember(name.name.clone().into()),
            )),
        }
        cursor.colon()?;
        cursor.peek()?;
        let start = cursor.position();
        cursor.skip_value().at_member(&name.name)?;
        if let Some(member) = member {
            let value = start..cursor.position();
            self.members.push((member, name.at, value));
        }
        Ok(true)
    }

    pub(super) fn value(&self, member: HeaderMember) -> Option<Range<usize>> {
        self.members
            .iter()
            .find(|(found, ..)| *found == member)
            .map(|(_, _, value)| value.clone())
    }

    /// Keep the fault that comes first in the text.
    pub(super) fn record(&mut self, fault: Box<Fault>) {
        if self
            .fault
            .as_ref()
            .is_none_or(|known| fault.offset < known.offset)
        {
            self.fault = Some(fault);
        }
    }
}
