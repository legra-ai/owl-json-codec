//! Reading a whole header.

use std::ops::Range;

use iri_rfc3987::Iri;

use super::{
    members::HeaderParts,
    outline::{HeaderMember, Outline},
};
use crate::{
    ErrorKind, Header, HeaderFault, Limits, PrefixFault,
    header::{FORMAT_VERSION, Prefixes},
    json::{Cursor, Fault, Parsed, TextEnd, ValueKind, WithinPath},
    parse::{Context, Parser},
};

/// The text of a header, without the `axioms` member of the pretty form.
pub(crate) struct HeaderText<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) end: TextEnd,
    pub(crate) scope: &'a Iri<String>,
    pub(crate) limits: &'a Limits,
}

impl HeaderText<'_> {
    /// Read the header and the offset after it.
    ///
    /// Prefixes may be declared after the members that use them, so the first
    /// pass only finds the members and checks the JSON. The second reads the
    /// members, and the error that comes first in the text wins. Two errors
    /// go before all others, because they say how to read the rest: a missing
    /// `owlJson` and an unsupported version.
    pub(crate) fn read(&self) -> Parsed<(Header, usize)> {
        let mut cursor = Cursor::new(self.bytes, self.end, self.limits);
        match cursor.value_kind()? {
            ValueKind::Object => {}
            _ => return Err(cursor.fault(HeaderFault::NotAnObject)),
        }
        let start = cursor.position();
        let mut outline = Outline::read(&mut cursor)?;
        let Some(version) = outline.value(HeaderMember::Version) else {
            return Err(match outline.fault {
                Some(fault) if Self::cuts_short(&fault) => fault,
                _ => Fault::new(start, HeaderFault::MissingVersion),
            });
        };
        self.version(version)?;

        let mut prefixes = Prefixes::default();
        let mut prefixes_complete = outline.fault.is_none();
        if let Some(value) = outline.value(HeaderMember::Prefixes) {
            prefixes_complete = true;
            if let Err(fault) = self
                .parser(&value, &Prefixes::default())
                .prefixes(&mut prefixes)
                .at_member(HeaderMember::Prefixes.name())
            {
                prefixes_complete = false;
                outline.record(shifted(fault, value.start));
            }
        }
        let mut parts = HeaderParts::default();
        for (member, _, value) in outline.members.clone() {
            let result = self
                .parser(&value, &prefixes)
                .member(member, &mut parts)
                .at_member(member.name());
            if let Err(fault) = result {
                let undeclared =
                    matches!(fault.kind, ErrorKind::Prefix(PrefixFault::Undeclared(_)));
                // The declaration may be in the part that could not be read.
                if !undeclared || prefixes_complete {
                    outline.record(shifted(fault, value.start));
                }
                break;
            }
        }
        if let Some(fault) = outline.fault {
            return Err(fault);
        }
        let header = parts.build(prefixes).map_err(|kind| {
            let at = outline
                .members
                .iter()
                .find(|(member, ..)| *member == HeaderMember::OntologyVersion)
                .map_or(start, |(_, name, _)| *name);
            Fault::new(at, kind)
        })?;
        Ok((header, cursor.position()))
    }

    /// Whether the fault kept the first pass from seeing the whole object, so
    /// that a missing member proves nothing.
    fn cuts_short(fault: &Fault) -> bool {
        !matches!(
            fault.kind,
            ErrorKind::UnexpectedMember(_) | ErrorKind::Graph(_)
        )
    }

    fn version(&self, value: Range<usize>) -> Parsed<()> {
        let prefixes = Prefixes::default();
        let mut parser = self.parser(&value, &prefixes);
        let name = HeaderMember::Version.name();
        let version = parser
            .only_string()
            .at_member(name)
            .map_err(|fault| shifted(fault, value.start))?;
        if version == FORMAT_VERSION {
            return Ok(());
        }
        Err(Fault::new(
            value.start,
            ErrorKind::UnsupportedVersion(version.into()),
        ))
        .at_member(name)
    }

    /// A parser of one member's value, which the first pass has checked.
    fn parser<'p>(&'p self, value: &Range<usize>, prefixes: &'p Prefixes) -> Parser<'p> {
        let context = Context {
            prefixes,
            scope: self.scope,
            limits: self.limits,
            graphs: false,
        };
        Parser::new(&self.bytes[value.clone()], TextEnd::Complete, context)
    }
}

/// Move a fault found in a value to its place in the header.
fn shifted(mut fault: Box<Fault>, start: usize) -> Box<Fault> {
    fault.offset += start;
    fault
}
