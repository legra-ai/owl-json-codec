//! The arguments of every axiom other than a declaration.

use owl_structural_model::{Axiom, DataArity, KeyProperties, StructuralModelError};

use super::{Parser, arguments::Arguments};
use crate::{
    ArgumentFault, Construct,
    json::{Parsed, WithinPath},
};

/// The outcome of the model's own check of already parsed arguments.
type Checked = Result<Axiom, StructuralModelError>;

impl Parser<'_> {
    /// Read the value of an axiom's construct key.
    pub(super) fn axiom(&mut self, construct: Construct) -> Parsed<Axiom> {
        let name = construct.name();
        let object = match construct {
            Construct::FunctionalObjectProperty => Axiom::functional_object_property,
            Construct::InverseFunctionalObjectProperty => Axiom::inverse_functional_object_property,
            Construct::ReflexiveObjectProperty => Axiom::reflexive_object_property,
            Construct::IrreflexiveObjectProperty => Axiom::irreflexive_object_property,
            Construct::SymmetricObjectProperty => Axiom::symmetric_object_property,
            Construct::AsymmetricObjectProperty => Axiom::asymmetric_object_property,
            Construct::TransitiveObjectProperty => Axiom::transitive_object_property,
            Construct::FunctionalDataProperty => {
                return self
                    .iri()
                    .map(Axiom::functional_data_property)
                    .at_member(name);
            }
            _ => return self.axiom_arguments(construct),
        };
        self.object_property().map(object).at_member(name)
    }

    fn axiom_arguments(&mut self, construct: Construct) -> Parsed<Axiom> {
        let mut arguments = Arguments::open(self, construct)?;
        let checked = match construct {
            Construct::EquivalentClasses
            | Construct::DisjointClasses
            | Construct::DisjointUnion
            | Construct::EquivalentObjectProperties
            | Construct::DisjointObjectProperties
            | Construct::EquivalentDataProperties
            | Construct::DisjointDataProperties
            | Construct::SameIndividual
            | Construct::DifferentIndividuals => self.set_axiom(&mut arguments, construct)?,
            Construct::ClassAssertion
            | Construct::ObjectPropertyAssertion
            | Construct::NegativeObjectPropertyAssertion
            | Construct::DataPropertyAssertion
            | Construct::NegativeDataPropertyAssertion
            | Construct::AnnotationAssertion => Ok(self.assertion(&mut arguments, construct)?),
            Construct::HasKey => self.has_key(&mut arguments)?,
            _ => Ok(self.schema_axiom(&mut arguments, construct)?),
        };
        let axiom =
            checked.map_err(|error| arguments.fault(self, ArgumentFault::Structure(error)))?;
        arguments.close(self)?;
        Ok(axiom)
    }

    /// Axioms over a set of two or more arguments.
    fn set_axiom(&mut self, arguments: &mut Arguments, construct: Construct) -> Parsed<Checked> {
        Ok(match construct {
            Construct::EquivalentClasses => {
                Axiom::equivalent_classes(arguments.rest(self, 2, Self::class_expression)?)
            }
            Construct::DisjointClasses => {
                Axiom::disjoint_classes(arguments.rest(self, 2, Self::class_expression)?)
            }
            Construct::DisjointUnion => {
                let class = arguments.required(self, Self::iri)?;
                Axiom::disjoint_union(class, arguments.rest(self, 2, Self::class_expression)?)
            }
            Construct::EquivalentObjectProperties => Axiom::equivalent_object_properties(
                arguments.rest(self, 2, Self::object_property)?,
            ),
            Construct::DisjointObjectProperties => {
                Axiom::disjoint_object_properties(arguments.rest(self, 2, Self::object_property)?)
            }
            Construct::EquivalentDataProperties => {
                Axiom::equivalent_data_properties(arguments.rest(self, 2, Self::iri)?)
            }
            Construct::DisjointDataProperties => {
                Axiom::disjoint_data_properties(arguments.rest(self, 2, Self::iri)?)
            }
            Construct::SameIndividual => {
                Axiom::same_individual(arguments.rest(self, 2, Self::individual)?)
            }
            _ => Axiom::different_individuals(arguments.rest(self, 2, Self::individual)?),
        })
    }

    fn assertion(&mut self, arguments: &mut Arguments, construct: Construct) -> Parsed<Axiom> {
        Ok(match construct {
            Construct::ClassAssertion => {
                let class = arguments.required(self, Self::class_expression)?;
                Axiom::class_assertion(class, arguments.required(self, Self::individual)?)
            }
            Construct::ObjectPropertyAssertion | Construct::NegativeObjectPropertyAssertion => {
                let property = arguments.required(self, Self::object_property)?;
                let source = arguments.required(self, Self::individual)?;
                let target = arguments.required(self, Self::individual)?;
                if construct == Construct::ObjectPropertyAssertion {
                    Axiom::object_property_assertion(property, source, target)
                } else {
                    Axiom::negative_object_property_assertion(property, source, target)
                }
            }
            Construct::DataPropertyAssertion | Construct::NegativeDataPropertyAssertion => {
                let property = arguments.required(self, Self::iri)?;
                let source = arguments.required(self, Self::individual)?;
                let value = arguments.required(self, Self::literal)?;
                if construct == Construct::DataPropertyAssertion {
                    Axiom::data_property_assertion(property, source, value)
                } else {
                    Axiom::negative_data_property_assertion(property, source, value)
                }
            }
            _ => {
                let property = arguments.required(self, Self::iri)?;
                let subject = arguments.required(self, Self::annotation_subject)?;
                let value = arguments.required(self, Self::annotation_value)?;
                Axiom::annotation_assertion(property, subject, value)
            }
        })
    }

    fn has_key(&mut self, arguments: &mut Arguments) -> Parsed<Checked> {
        let class = arguments.required(self, Self::class_expression)?;
        let object = arguments.required(self, |parser| {
            let mut items = Arguments::open_nested(parser)?;
            items.rest(parser, 0, Self::object_property)
        })?;
        let data = arguments.required(self, |parser| {
            let mut items = Arguments::open_nested(parser)?;
            items.rest(parser, 0, Self::iri)
        })?;
        if object.is_empty() && data.is_empty() {
            return Err(arguments.fault(self, ArgumentFault::EmptyKey));
        }
        Ok(KeyProperties::try_new(object, data).map(|keys| Axiom::has_key(class, keys)))
    }

    /// Axioms about classes and properties with two arguments.
    fn schema_axiom(&mut self, arguments: &mut Arguments, construct: Construct) -> Parsed<Axiom> {
        Ok(match construct {
            Construct::SubClassOf => {
                let sub_class = arguments.required(self, Self::class_expression)?;
                Axiom::sub_class_of(sub_class, arguments.required(self, Self::class_expression)?)
            }
            Construct::SubObjectPropertyOf => {
                let sub_property = arguments.required(self, Self::sub_object_property)?;
                let super_property = arguments.required(self, Self::object_property)?;
                Axiom::sub_object_property_of(sub_property, super_property)
            }
            Construct::InverseObjectProperties => {
                let first = arguments.required(self, Self::object_property)?;
                Axiom::inverse_object_properties(
                    first,
                    arguments.required(self, Self::object_property)?,
                )
            }
            Construct::ObjectPropertyDomain => {
                let property = arguments.required(self, Self::object_property)?;
                let domain = arguments.required(self, Self::class_expression)?;
                Axiom::object_property_domain(property, domain)
            }
            Construct::ObjectPropertyRange => {
                let property = arguments.required(self, Self::object_property)?;
                let range = arguments.required(self, Self::class_expression)?;
                Axiom::object_property_range(property, range)
            }
            Construct::DataPropertyDomain => {
                let property = arguments.required(self, Self::iri)?;
                let domain = arguments.required(self, Self::class_expression)?;
                Axiom::data_property_domain(property, domain)
            }
            Construct::DataPropertyRange => {
                let property = arguments.required(self, Self::iri)?;
                let range = arguments.required(self, Self::unary_data_range)?;
                Axiom::data_property_range(property, range)
            }
            Construct::DatatypeDefinition => {
                let datatype = arguments.required(self, Self::iri)?;
                let range =
                    arguments.required(self, |parser| parser.data_range(DataArity::UNARY))?;
                Axiom::datatype_definition(datatype, range)
            }
            _ => return self.iri_pair(arguments, construct),
        })
    }

    /// Axioms with two IRIs.
    fn iri_pair(&mut self, arguments: &mut Arguments, construct: Construct) -> Parsed<Axiom> {
        let first = arguments.required(self, Self::iri)?;
        let second = arguments.required(self, Self::iri)?;
        Ok(match construct {
            Construct::SubDataPropertyOf => Axiom::sub_data_property_of(first, second),
            Construct::SubAnnotationPropertyOf => Axiom::sub_annotation_property_of(first, second),
            Construct::AnnotationPropertyDomain => Axiom::annotation_property_domain(first, second),
            _ => Axiom::annotation_property_range(first, second),
        })
    }
}
