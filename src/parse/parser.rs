//! The parser's state and the rules every construct object shares.

use iri_namespace::{ExpansionError, PrefixLabel};
use iri_rfc3987::Iri;

use crate::{
    ArgumentFault, Construct, ConstructFault, ErrorKind, GraphFault, IriFault, JsonFault,
    LimitKind, Limits, PrefixFault,
    header::{Prefixes, SYNTAX},
    json::{Cursor, Fault, Parsed, TextEnd, ValueKind},
};

/// The member that holds annotations.
pub(super) const ANNOTATIONS: &str = "annotations";
/// The member that names the graph of an axiom.
pub(crate) const GRAPH: &str = "graph";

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
    /// The bytes of the IRIs that prefixed names stood for. `None` when the
    /// text is too short to exceed the limit, as almost every axiom is: then
    /// nothing is counted.
    expanded: Option<usize>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(bytes: &'a [u8], end: TextEnd, context: Context<'a>) -> Self {
        let most = context.prefixes.most_expanded(bytes.len());
        Self {
            cursor: Cursor::new(bytes, end, context.limits),
            context,
            expanded: (most > context.limits.expanded_bytes.get()).then_some(0),
        }
    }

    /// The same parser for more of a text in which prefixed names already
    /// stood for `expanded` bytes.
    pub(super) fn after_names(mut self, expanded: usize) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// The bytes of the IRIs that prefixed names stood for, if counted.
    pub(super) fn expanded(&self) -> usize {
        self.expanded.unwrap_or_default()
    }

    /// Expand a prefixed name, unless the limit does not allow its IRI.
    #[inline]
    pub(super) fn expand(&mut self, name: &str) -> Result<Iri<String>, ErrorKind> {
        if let Some(expanded) = self.expanded {
            self.expanded = Some(self.count(expanded, name)?);
        }
        self.context
            .prefixes
            .expand(name)
            .map_err(|error| Self::not_expanded(name, error))
    }

    /// Add the IRI that `name` stands for to the `expanded` bytes.
    #[cold]
    fn count(&self, expanded: usize, name: &str) -> Result<usize, LimitKind> {
        let limit = self.context.limits.expanded_bytes.get();
        expanded
            .checked_add(self.context.prefixes.expanded_len(name))
            .filter(|&bytes| bytes <= limit)
            .ok_or(LimitKind::ExpandedBytes { limit })
    }

    #[cold]
    fn not_expanded(name: &str, error: ExpansionError) -> ErrorKind {
        let prefix = name.split(':').next().unwrap_or_default();
        match error {
            ExpansionError::UnknownPrefix { .. } if Self::is_label(prefix) => {
                PrefixFault::Undeclared(prefix.into()).into()
            }
            ExpansionError::InvalidIri { text } => IriFault::NotAbsolute(text.into()).into(),
            _ => IriFault::NotAReference(name.into()).into(),
        }
    }

    fn is_label(text: &str) -> bool {
        PrefixLabel::try_new(text).is_ok_and(|label| SYNTAX.accepts_prefix(&label))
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
