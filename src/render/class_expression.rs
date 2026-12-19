//! Class expressions.

use iri_rfc3987::Iri;
use owl_structural_model::{
    BuiltInEntity, Cardinality, ClassExpression, DataRange, ObjectPropertyExpression,
    UnaryDataRange,
};

use super::renderer::{Rendered, Renderer};
use crate::Construct;

impl Renderer<'_> {
    pub(super) fn class_expression(&mut self, class: &ClassExpression) -> Rendered {
        match class {
            ClassExpression::Named(iri) => {
                self.iri(iri);
                return Ok(());
            }
            ClassExpression::ObjectIntersectionOf(operands) => {
                self.open_array(Construct::ObjectIntersectionOf);
                self.set(operands, 2, Self::class_expression)?;
            }
            ClassExpression::ObjectUnionOf(operands) => {
                self.open_array(Construct::ObjectUnionOf);
                self.set(operands, 2, Self::class_expression)?;
            }
            ClassExpression::ObjectComplementOf(operand) => {
                self.open(Construct::ObjectComplementOf);
                self.class_expression(operand)?;
                self.out.push('}');
                return Ok(());
            }
            ClassExpression::ObjectOneOf(individuals) => {
                self.open_array(Construct::ObjectOneOf);
                self.set(individuals, 1, Self::individual)?;
            }
            ClassExpression::ObjectSomeValuesFrom { property, filler } => {
                self.object_quantifier(Construct::ObjectSomeValuesFrom, property, filler)?;
            }
            ClassExpression::ObjectAllValuesFrom { property, filler } => {
                self.object_quantifier(Construct::ObjectAllValuesFrom, property, filler)?;
            }
            ClassExpression::ObjectHasValue {
                property,
                individual,
            } => {
                self.open_array(Construct::ObjectHasValue);
                self.object_property(property)?;
                self.comma();
                self.individual(individual)?;
            }
            ClassExpression::ObjectHasSelf { property } => {
                self.open(Construct::ObjectHasSelf);
                self.object_property(property)?;
                self.out.push('}');
                return Ok(());
            }
            ClassExpression::ObjectMinCardinality { .. }
            | ClassExpression::ObjectMaxCardinality { .. }
            | ClassExpression::ObjectExactCardinality { .. } => {
                self.object_cardinality(class)?;
            }
            _ => self.data_restriction(class)?,
        }
        self.out.push_str("]}");
        Ok(())
    }

    fn object_quantifier(
        &mut self,
        construct: Construct,
        property: &ObjectPropertyExpression,
        filler: &ClassExpression,
    ) -> Rendered {
        self.open_array(construct);
        self.object_property(property)?;
        self.comma();
        self.class_expression(filler)
    }

    fn object_cardinality(&mut self, class: &ClassExpression) -> Rendered {
        let (construct, cardinality, property, filler) = match class {
            ClassExpression::ObjectMinCardinality {
                cardinality,
                property,
                filler,
            } => (
                Construct::ObjectMinCardinality,
                cardinality,
                property,
                filler,
            ),
            ClassExpression::ObjectMaxCardinality {
                cardinality,
                property,
                filler,
            } => (
                Construct::ObjectMaxCardinality,
                cardinality,
                property,
                filler,
            ),
            ClassExpression::ObjectExactCardinality {
                cardinality,
                property,
                filler,
            } => (
                Construct::ObjectExactCardinality,
                cardinality,
                property,
                filler,
            ),
            _ => unreachable!("the caller matched an object cardinality"),
        };
        self.open_array(construct);
        self.cardinality(cardinality);
        self.comma();
        self.object_property(property)?;
        if matches!(&**filler, ClassExpression::Named(iri) if iri.as_str() == BuiltInEntity::Thing.as_str())
        {
            return Ok(());
        }
        self.comma();
        self.class_expression(filler)
    }

    /// The restrictions on data properties.
    fn data_restriction(&mut self, class: &ClassExpression) -> Rendered {
        match class {
            ClassExpression::DataSomeValuesFrom { properties, range } => {
                self.data_quantifier(Construct::DataSomeValuesFrom, properties, range)
            }
            ClassExpression::DataAllValuesFrom { properties, range } => {
                self.data_quantifier(Construct::DataAllValuesFrom, properties, range)
            }
            ClassExpression::DataHasValue { property, value } => {
                self.open_array(Construct::DataHasValue);
                self.iri(property);
                self.comma();
                self.literal(value);
                Ok(())
            }
            ClassExpression::DataMinCardinality {
                cardinality,
                property,
                range,
            } => self.data_cardinality(Construct::DataMinCardinality, cardinality, property, range),
            ClassExpression::DataMaxCardinality {
                cardinality,
                property,
                range,
            } => self.data_cardinality(Construct::DataMaxCardinality, cardinality, property, range),
            ClassExpression::DataExactCardinality {
                cardinality,
                property,
                range,
            } => self.data_cardinality(
                Construct::DataExactCardinality,
                cardinality,
                property,
                range,
            ),
            _ => unreachable!("the caller matched a data restriction"),
        }
    }

    fn data_quantifier(
        &mut self,
        construct: Construct,
        properties: &[Iri<String>],
        range: &DataRange,
    ) -> Rendered {
        self.open_array(construct);
        self.list(properties, |renderer, property| {
            renderer.iri(property);
            Ok(())
        })?;
        self.comma();
        self.data_range(range, properties.len())
    }

    fn data_cardinality(
        &mut self,
        construct: Construct,
        cardinality: &Cardinality,
        property: &Iri<String>,
        range: &UnaryDataRange,
    ) -> Rendered {
        self.open_array(construct);
        self.cardinality(cardinality);
        self.comma();
        self.iri(property);
        let range = range.as_data_range();
        if matches!(range, DataRange::Datatype(iri) if iri.as_str() == BuiltInEntity::Literal.as_str())
        {
            return Ok(());
        }
        self.comma();
        self.data_range(range, 1)
    }
}
