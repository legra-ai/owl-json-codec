//! Strings that name something: IRIs, individuals and cardinalities.

use std::borrow::Cow;

use iri_namespace::{ExpansionError, LocalGrammar, PrefixLabel};
use iri_rfc3987::Iri;
use owl_structural_model::{BlankNodeId, Cardinality, Individual};

use super::Parser;
use crate::{
    ArgumentFault, ErrorKind, ForbiddenValue, IriFault, PrefixFault,
    header::SYNTAX,
    json::{Fault, Parsed, ValueKind},
};

/// The start of an anonymous individual's string.
const ANONYMOUS: &str = "_:";

impl<'a> Parser<'a> {
    /// Read a string where only a string is allowed.
    pub(super) fn only_string(&mut self) -> Parsed<Cow<'a, str>> {
        match self.cursor.value_kind()? {
            ValueKind::String => self.cursor.string(),
            ValueKind::Object => self.misplaced_object(),
            ValueKind::Array => Err(self.cursor.fault(ArgumentFault::UnexpectedArray)),
            ValueKind::Forbidden(value) => Err(self.cursor.fault(value)),
        }
    }

    /// Read an IRI reference.
    pub(super) fn iri(&mut self) -> Parsed<Iri<String>> {
        let (at, text) = self.string_at()?;
        self.resolve(&text).map_err(|kind| Fault::new(at, kind))
    }

    /// Read a string where only a string is allowed, with its offset.
    pub(super) fn string_at(&mut self) -> Parsed<(usize, Cow<'a, str>)> {
        let text = self.only_string()?;
        Ok((self.cursor.string_start(), text))
    }

    /// The IRI that the IRI reference `text` stands for.
    pub(super) fn resolve(&self, text: &str) -> Result<Iri<String>, ErrorKind> {
        if let Some(rest) = text.strip_prefix('<') {
            let Some(iri) = rest.strip_suffix('>') else {
                return Err(IriFault::NotAReference(text.into()).into());
            };
            return Self::absolute(iri);
        }
        self.context.prefixes.expand(text).map_err(|error| {
            let prefix = text.split(':').next().unwrap_or_default();
            match error {
                ExpansionError::UnknownPrefix { .. } if Self::is_label(prefix) => {
                    PrefixFault::Undeclared(prefix.into()).into()
                }
                ExpansionError::InvalidIri { text } => IriFault::NotAbsolute(text.into()).into(),
                _ => IriFault::NotAReference(text.into()).into(),
            }
        })
    }

    /// Parse an IRI written without angle brackets.
    pub(super) fn absolute(text: &str) -> Result<Iri<String>, ErrorKind> {
        Iri::parse_owned(text.to_owned())
            .map_err(|(_, text)| IriFault::NotAbsolute(text.into()).into())
    }

    fn is_label(text: &str) -> bool {
        PrefixLabel::try_new(text).is_ok_and(|label| SYNTAX.accepts_prefix(&label))
    }

    /// Read a named or anonymous individual.
    pub(super) fn individual(&mut self) -> Parsed<Individual> {
        let (at, text) = self.string_at()?;
        self.named_or_anonymous(&text)
            .map_err(|kind| Fault::new(at, kind))
    }

    /// The individual that `text` names.
    pub(super) fn named_or_anonymous(&self, text: &str) -> Result<Individual, ErrorKind> {
        let Some(label) = text.strip_prefix(ANONYMOUS) else {
            return self.resolve(text).map(Individual::named);
        };
        // SPARQL 1.0: BLANK_NODE_LABEL ::= '_:' PN_LOCAL
        if label.is_empty() || LocalGrammar::PnLocalSparql10.validate(label).is_err() {
            return Err(ErrorKind::AnonymousLabel(label.into()));
        }
        BlankNodeId::try_new(self.context.scope.clone(), label.to_owned())
            .map(Individual::anonymous)
            .map_err(|_| ErrorKind::AnonymousLabel(label.into()))
    }

    /// Read a cardinality.
    pub(super) fn cardinality(&mut self) -> Parsed<Cardinality> {
        match self.cursor.value_kind()? {
            ValueKind::Forbidden(ForbiddenValue::Number) => {
                return Err(self.cursor.fault(ErrorKind::Cardinality));
            }
            ValueKind::String | ValueKind::Object | ValueKind::Array | ValueKind::Forbidden(_) => {}
        }
        let (at, text) = self.string_at()?;
        let canonical = text == "0" || !text.starts_with('0');
        match Cardinality::try_new(text) {
            Ok(cardinality) if canonical => Ok(cardinality),
            _ => Err(Fault::new(at, ErrorKind::Cardinality)),
        }
    }
}
