//! Data ranges, whose arity follows from their position.

use iri_rfc3987::Iri;
use owl_structural_model::{DataArity, DataRange, FacetRestriction, UnaryDataRange};

use super::{Parser, arguments::Arguments};
use crate::{
    ArgumentFault, Construct, ConstructFamily, ErrorKind,
    json::{Fault, Parsed, ValueKind, WithinPath},
};

impl Parser<'_> {
    /// Read a data range in a position that requires `arity`.
    pub(super) fn data_range(&mut self, arity: DataArity) -> Parsed<DataRange> {
        if self.cursor.value_kind()? != ValueKind::Object {
            return self
                .iri()
                .map(|datatype| Self::datatype_of(datatype, arity));
        }
        let construct =
            self.open_construct(|construct| construct.family() == ConstructFamily::DataRange)?;
        if construct == Construct::DataComplementOf {
            let operand = self.data_range(arity).at_member(construct.name())?;
            self.close_construct(construct)?;
            return Ok(DataRange::data_complement_of(operand));
        }
        if !arity.is_unary()
            && matches!(
                construct,
                Construct::DataOneOf | Construct::DatatypeRestriction
            )
        {
            return Err(Fault::new(
                self.cursor.string_start(),
                ErrorKind::UnaryRange {
                    construct,
                    arity: arity.get(),
                },
            ));
        }
        let mut arguments = Arguments::open(self, construct)?;
        let range = match construct {
            Construct::DataIntersectionOf | Construct::DataUnionOf => {
                let operands = arguments.rest(self, 2, |parser| parser.data_range(arity))?;
                if construct == Construct::DataUnionOf {
                    DataRange::data_union_of(operands)
                } else {
                    DataRange::data_intersection_of(operands)
                }
            }
            Construct::DataOneOf => {
                DataRange::data_one_of(arguments.rest(self, 1, Self::literal)?)
            }
            _ => {
                let datatype = arguments.required(self, Self::iri)?;
                let facets = self.facets(&mut arguments)?;
                DataRange::datatype_restriction(datatype, facets)
            }
        };
        let range =
            range.map_err(|error| arguments.fault(self, ArgumentFault::Structure(error)))?;
        self.close_construct(construct)?;
        Ok(range)
    }

    pub(super) fn unary_data_range(&mut self) -> Parsed<UnaryDataRange> {
        let at = self.cursor.position();
        let range = self.data_range(DataArity::UNARY)?;
        UnaryDataRange::try_new(range)
            .map_err(|error| Fault::new(at, ArgumentFault::Structure(error)))
    }

    /// The named datatype `iri` in a position that requires `arity`.
    pub(super) fn datatype_of(iri: Iri<String>, arity: DataArity) -> DataRange {
        if arity.is_unary() {
            DataRange::datatype(iri)
        } else {
            DataRange::nary_datatype(iri, arity).expect("the arity is two or more")
        }
    }

    /// Alternating facets and values, at least one pair.
    fn facets(&mut self, arguments: &mut Arguments) -> Parsed<Vec<FacetRestriction>> {
        // bounded: the line length and operand limits.
        let mut facets = Vec::new();
        while let Some(facet) = arguments.optional(self, Self::facet)? {
            let Some(value) = arguments.optional(self, Self::facet_value)? else {
                return Err(arguments.fault(self, ArgumentFault::FacetWithoutValue));
            };
            facets.push(FacetRestriction::new(facet, value));
        }
        if facets.is_empty() {
            return Err(arguments.fault(self, ArgumentFault::TooFew { minimum: 3 }));
        }
        Ok(facets)
    }

    fn facet(&mut self) -> Parsed<Iri<String>> {
        if self.cursor.value_kind()? == ValueKind::Object {
            return Err(self.cursor.fault(ArgumentFault::FacetOrder));
        }
        self.iri()
    }

    fn facet_value(&mut self) -> Parsed<owl_structural_model::OwlLiteral> {
        if self.cursor.value_kind()? == ValueKind::String {
            return Err(self.cursor.fault(ArgumentFault::FacetOrder));
        }
        self.literal()
    }
}
