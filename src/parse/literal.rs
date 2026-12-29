//! Literals.

use std::borrow::Cow;

use iri_rfc3987::Iri;
use owl_structural_model::OwlLiteral;
use rdf_structural_model::{BaseDirection, LanguageTag, RDF_PLAIN_LITERAL};

use super::{Parser, arguments::Arguments};
use crate::{
    ArgumentFault, Construct, ErrorKind, LiteralFault,
    json::{Fault, Parsed, WithinPath},
};

impl Parser<'_> {
    /// Read a literal object.
    pub(super) fn literal(&mut self) -> Parsed<OwlLiteral> {
        let construct = self.open_construct(|construct| construct == Construct::Literal)?;
        let literal = self.literal_items()?;
        self.close_construct(construct)?;
        Ok(literal)
    }

    fn literal_items(&mut self) -> Parsed<OwlLiteral> {
        let mut items = Arguments::open(self, Construct::Literal)?;
        let Some(lexical) = items.optional(self, Self::only_string)? else {
            return Err(items.fault(self, ArgumentFault::TooFew { minimum: 1 }));
        };
        let Some((at, second)) = items.optional(self, Self::string_at)? else {
            return Ok(OwlLiteral::string(lexical));
        };
        let in_second = |kind: ErrorKind| {
            Err::<OwlLiteral, _>(Fault::new(at, kind))
                .at_index(1)
                .at_member(Construct::Literal.name())
        };
        let Some(tag) = second.strip_prefix('@') else {
            if Self::direction(&second).is_some() {
                return in_second(LiteralFault::DirectionWithoutLanguage.into());
            }
            let literal = match self.datatype(lexical, &second) {
                Ok(literal) => literal,
                Err(kind) => return in_second(kind),
            };
            items.optional(self, Self::direction_without_language)?;
            items.close(self)?;
            return Ok(literal);
        };
        let Ok(language) = LanguageTag::try_new(tag.to_owned()) else {
            return in_second(LiteralFault::LanguageTag(tag.into()).into());
        };
        let direction = items.optional(self, Self::base_direction)?;
        items.close(self)?;
        Ok(match direction {
            None => OwlLiteral::language_tagged(lexical, language),
            Some(direction) => OwlLiteral::directional(lexical, language, direction),
        })
    }

    /// The literal `lexical` of the datatype that `reference` names.
    fn datatype(
        &mut self,
        lexical: Cow<'_, str>,
        reference: &str,
    ) -> Result<OwlLiteral, ErrorKind> {
        let datatype: Iri<String> = self.resolve(reference)?;
        if datatype.as_str() == RDF_PLAIN_LITERAL {
            return Ok(OwlLiteral::from_plain_literal(lexical));
        }
        let name: Box<str> = datatype.as_str().into();
        OwlLiteral::typed(lexical, datatype).map_err(|_| LiteralFault::ImpliedDatatype(name).into())
    }

    /// The third item after a datatype: always an error.
    fn direction_without_language(&mut self) -> Parsed<()> {
        self.only_string()?;
        Err(Fault::new(
            self.cursor.string_start(),
            LiteralFault::DirectionWithoutLanguage,
        ))
    }

    fn base_direction(&mut self) -> Parsed<BaseDirection> {
        let (at, text) = self.string_at()?;
        Self::direction(&text).ok_or_else(|| Fault::new(at, LiteralFault::Direction(text.into())))
    }

    fn direction(text: &str) -> Option<BaseDirection> {
        [BaseDirection::Ltr, BaseDirection::Rtl]
            .into_iter()
            .find(|direction| direction.as_str() == text)
    }
}
