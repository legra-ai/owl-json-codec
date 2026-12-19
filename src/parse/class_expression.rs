//! Class expressions.

use iri_rfc3987::Iri;
use owl_structural_model::{ClassExpression, DataArity, DataRange, StructuralModelError};

use super::{Parser, arguments::Arguments};
use crate::{
    ArgumentFault, Construct, ConstructFamily, ConstructFault,
    json::{Fault, Parsed, ValueKind, WithinPath},
};

/// One element of a data quantifier.
enum QuantifierElement {
    /// A data property, or a named datatype when it is the last element.
    Named(Iri<String>),
    /// A data range, which must be the last element.
    Range(DataRange),
}

impl Parser<'_> {
    pub(super) fn class_expression(&mut self) -> Parsed<ClassExpression> {
        if self.cursor.value_kind()? != ValueKind::Object {
            return self.iri().map(ClassExpression::named);
        }
        let construct = self
            .open_construct(|construct| construct.family() == ConstructFamily::ClassExpression)?;
        let expression = match construct {
            Construct::ObjectComplementOf => self
                .class_expression()
                .map(ClassExpression::object_complement_of)
                .at_member(construct.name())?,
            Construct::ObjectHasSelf => self
                .object_property()
                .map(ClassExpression::object_has_self)
                .at_member(construct.name())?,
            _ => self.class_arguments(construct)?,
        };
        self.close_construct(construct)?;
        Ok(expression)
    }

    /// The class expressions whose arguments are an array.
    fn class_arguments(&mut self, construct: Construct) -> Parsed<ClassExpression> {
        let mut arguments = Arguments::open(self, construct)?;
        let result = match construct {
            Construct::ObjectIntersectionOf => ClassExpression::object_intersection_of(
                arguments.rest(self, 2, Self::class_expression)?,
            ),
            Construct::ObjectUnionOf => {
                ClassExpression::object_union_of(arguments.rest(self, 2, Self::class_expression)?)
            }
            Construct::ObjectOneOf => {
                ClassExpression::object_one_of(arguments.rest(self, 1, Self::individual)?)
            }
            Construct::DataSomeValuesFrom | Construct::DataAllValuesFrom => {
                self.data_quantifier(&mut arguments, construct)?
            }
            Construct::ObjectSomeValuesFrom
            | Construct::ObjectAllValuesFrom
            | Construct::ObjectHasValue
            | Construct::ObjectMinCardinality
            | Construct::ObjectMaxCardinality
            | Construct::ObjectExactCardinality => {
                Ok(self.object_restriction(&mut arguments, construct)?)
            }
            _ => Ok(self.data_restriction(&mut arguments, construct)?),
        };
        let expression =
            result.map_err(|error| arguments.fault(self, ArgumentFault::Structure(error)))?;
        arguments.close(self)?;
        Ok(expression)
    }

    fn object_restriction(
        &mut self,
        arguments: &mut Arguments,
        construct: Construct,
    ) -> Parsed<ClassExpression> {
        let cardinality = match construct {
            Construct::ObjectSomeValuesFrom | Construct::ObjectAllValuesFrom => {
                let property = arguments.required(self, Self::object_property)?;
                let filler = arguments.required(self, Self::class_expression)?;
                return Ok(if construct == Construct::ObjectSomeValuesFrom {
                    ClassExpression::object_some_values_from(property, filler)
                } else {
                    ClassExpression::object_all_values_from(property, filler)
                });
            }
            Construct::ObjectHasValue => {
                let property = arguments.required(self, Self::object_property)?;
                let individual = arguments.required(self, Self::individual)?;
                return Ok(ClassExpression::object_has_value(property, individual));
            }
            _ => arguments.required(self, Self::cardinality)?,
        };
        let property = arguments.required(self, Self::object_property)?;
        let filler = arguments.optional(self, Self::class_expression)?;
        Ok(match construct {
            Construct::ObjectMinCardinality => {
                ClassExpression::object_min_cardinality(cardinality, property, filler)
            }
            Construct::ObjectMaxCardinality => {
                ClassExpression::object_max_cardinality(cardinality, property, filler)
            }
            _ => ClassExpression::object_exact_cardinality(cardinality, property, filler),
        })
    }

    fn data_restriction(
        &mut self,
        arguments: &mut Arguments,
        construct: Construct,
    ) -> Parsed<ClassExpression> {
        if construct == Construct::DataHasValue {
            let property = arguments.required(self, Self::iri)?;
            let value = arguments.required(self, Self::literal)?;
            return Ok(ClassExpression::data_has_value(property, value));
        }
        let cardinality = arguments.required(self, Self::cardinality)?;
        let property = arguments.required(self, Self::iri)?;
        let range = arguments.optional(self, Self::unary_data_range)?;
        Ok(match construct {
            Construct::DataMinCardinality => {
                ClassExpression::data_min_cardinality(cardinality, property, range)
            }
            Construct::DataMaxCardinality => {
                ClassExpression::data_max_cardinality(cardinality, property, range)
            }
            _ => ClassExpression::data_exact_cardinality(cardinality, property, range),
        })
    }

    /// Properties, then a data range whose arity is their number. Which
    /// element is the last shows only at the end of the array.
    fn data_quantifier(
        &mut self,
        arguments: &mut Arguments,
        construct: Construct,
    ) -> Parsed<Result<ClassExpression, StructuralModelError>> {
        // bounded: the line length and operand limits.
        let mut properties: Vec<Iri<String>> = Vec::new();
        let mut range = None;
        loop {
            let at = arguments.count();
            let element = arguments.optional(self, |parser| parser.quantifier_element(at))?;
            match element {
                None => break,
                Some(QuantifierElement::Named(iri)) => properties.push(iri),
                Some(QuantifierElement::Range(found)) => {
                    range = Some(found);
                    // Any further element makes this range misplaced.
                    break;
                }
            }
        }
        let range = match range {
            Some(range) => range,
            None if properties.len() >= 2 => {
                let datatype = properties.pop().expect("two or more elements");
                Self::datatype_of(datatype, Self::arity(properties.len()))
            }
            None => {
                return Err(arguments.fault(self, ArgumentFault::TooFew { minimum: 2 }));
            }
        };
        Ok(if construct == Construct::DataSomeValuesFrom {
            ClassExpression::data_some_values_from(properties, range)
        } else {
            ClassExpression::data_all_values_from(properties, range)
        })
    }

    /// Element `index` of a data quantifier.
    fn quantifier_element(&mut self, index: usize) -> Parsed<QuantifierElement> {
        if self.cursor.value_kind()? != ValueKind::Object {
            return self.iri().map(QuantifierElement::Named);
        }
        let at = self.cursor.position();
        if index == 0 {
            // At least one property comes before the range.
            return self.misplaced_range(at);
        }
        let range = self.data_range(Self::arity(index))?;
        if self.cursor.peek()? == b',' {
            return self.misplaced_range(at);
        }
        Ok(QuantifierElement::Range(range))
    }

    /// The error of a data range object where a data property belongs.
    fn misplaced_range<T>(&mut self, at: usize) -> Parsed<T> {
        self.cursor.revisit(at);
        let construct =
            self.open_construct(|construct| construct.family() == ConstructFamily::DataRange)?;
        Err(Fault::new(
            self.cursor.string_start(),
            ConstructFault::Misplaced(construct),
        ))
    }

    fn arity(properties: usize) -> DataArity {
        DataArity::try_new(properties).expect("a quantifier has at least one property")
    }
}
