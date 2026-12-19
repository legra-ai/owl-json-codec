//! The parser's state and the rules every construct object shares.

use iri_rfc3987::Iri;

use crate::{
    ArgumentFault, Construct, ConstructFault, ErrorKind, GraphFault, JsonFault, Limits,
    header::Prefixes,
    json::{Cursor, Fault, Parsed, TextEnd, ValueKind},
};

/// The member that holds annotations.
pub(super) const ANNOTATIONS: &str = "annotations";
/// The member that names the graph of an axiom.
pub(super) const GRAPH: &str = "graph";

/// What a document's header settles for everything after it.
#[derive(Clone, Copy)]
pub(crate) struct Context<'c> {
    pub(crate) prefixes: &'c Prefixes,
    /// The scope of the document's anonymous individual labels.
    pub(crate) scope: &'c Iri<String>,
    pub(crate) limits: &'c Limits,
    /// Whether the header declares the `graph` extension.
    pub(crate) graphs: bool,
}

/// A recursive-descent parser over one line, header or axiom.
pub(crate) struct Parser<'a> {
    pub(super) cursor: Cursor<'a>,
    pub(super) context: Context<'a>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(bytes: &'a [u8], end: TextEnd, context: Context<'a>) -> Self {
        Self {
            cursor: Cursor::new(bytes, end, context.limits),
            context,
        }
    }

    /// The cursor, for what surrounds an axiom.
    pub(crate) fn cursor(&mut self) -> &mut Cursor<'a> {
        &mut self.cursor
    }

    /// Enter a construct object and read its construct key and colon. `allow`
    /// decides which constructs the position takes.
    pub(super) fn open_construct(
        &mut self,
        allow: impl FnOnce(Construct) -> bool,
    ) -> Parsed<Construct> {
        match self.cursor.value_kind()? {
            ValueKind::Object => self.cursor.enter()?,
            ValueKind::String => return Err(self.cursor.fault(ConstructFault::MisplacedString)),
            ValueKind::Array => return Err(self.cursor.fault(ArgumentFault::UnexpectedArray)),
            ValueKind::Forbidden(value) => return Err(self.cursor.fault(value)),
        }
        let object = self.cursor.position();
        let Some(key) = self.cursor.next_member(true)? else {
            return Err(Fault::new(object, ErrorKind::MissingConstructKey));
        };
        let fault = match Construct::from_name(&key.name) {
            Some(construct) if allow(construct) => {
                self.cursor.colon()?;
                return Ok(construct);
            }
            Some(construct) => ConstructFault::Misplaced(construct).into(),
            None if matches!(&*key.name, ANNOTATIONS | GRAPH) => ErrorKind::MissingConstructKey,
            None => ConstructFault::Unknown(key.name.into()).into(),
        };
        Err(Fault::new(key.at, fault))
    }

    /// Leave a construct object that takes no other members.
    pub(super) fn close_construct(&mut self, construct: Construct) -> Parsed<()> {
        let Some(member) = self.cursor.next_member(false)? else {
            return Ok(());
        };
        let kind = if &*member.name == GRAPH && construct != Construct::Literal {
            GraphFault::NotAnAxiom.into()
        } else {
            Self::unexpected_member(construct, &member.name)
        };
        Err(Fault::new(member.at, kind))
    }

    /// The error for member `name` after the key of `construct`.
    pub(super) fn unexpected_member(construct: Construct, name: &str) -> ErrorKind {
        match Construct::from_name(name) {
            Some(second) if second == construct => JsonFault::DuplicateMember(name.into()).into(),
            Some(second) => ErrorKind::SecondConstructKey(second),
            None => ErrorKind::UnexpectedMember(name.into()),
        }
    }

    /// The fault of an object in a position that takes only a string: the
    /// construct it holds is not allowed there, or it holds none.
    pub(super) fn misplaced_object<T>(&mut self) -> Parsed<T> {
        match self.open_construct(|_| false) {
            Err(fault) => Err(fault),
            Ok(_) => unreachable!("no construct is allowed"),
        }
    }
}
