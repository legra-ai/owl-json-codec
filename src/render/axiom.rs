//! Axioms.

use iri_rfc3987::Iri;
use owl_structural_model::{
    Axiom, Entity, EntityKind, Individual, KeyProperties, ObjectPropertyExpression, OwlLiteral,
    SubObjectPropertyExpression,
};

use super::renderer::{Rendered, Renderer};
use crate::{AxiomGraph, Construct};

impl Renderer<'_> {
    /// Write one axiom object.
    pub(crate) fn axiom(&mut self, axiom: &Axiom, graph: &AxiomGraph) -> Rendered {
        match axiom {
            Axiom::Declaration { entity, .. } => self.declaration(entity),
            Axiom::FunctionalObjectProperty { property, .. } => {
                self.characteristic(Construct::FunctionalObjectProperty, property)?;
            }
            Axiom::InverseFunctionalObjectProperty { property, .. } => {
                self.characteristic(Construct::InverseFunctionalObjectProperty, property)?;
            }
            Axiom::ReflexiveObjectProperty { property, .. } => {
                self.characteristic(Construct::ReflexiveObjectProperty, property)?;
            }
            Axiom::IrreflexiveObjectProperty { property, .. } => {
                self.characteristic(Construct::IrreflexiveObjectProperty, property)?;
            }
            Axiom::SymmetricObjectProperty { property, .. } => {
                self.characteristic(Construct::SymmetricObjectProperty, property)?;
            }
            Axiom::AsymmetricObjectProperty { property, .. } => {
                self.characteristic(Construct::AsymmetricObjectProperty, property)?;
            }
            Axiom::TransitiveObjectProperty { property, .. } => {
                self.characteristic(Construct::TransitiveObjectProperty, property)?;
            }
            Axiom::FunctionalDataProperty { property, .. } => {
                self.open(Construct::FunctionalDataProperty);
                self.iri(property);
            }
            _ => {
                self.arguments(axiom)?;
                self.out.push(']');
            }
        }
        self.annotations_member(axiom.annotations().as_slice())?;
        if let AxiomGraph::Named(graph) = graph {
            self.out.push_str(",\"graph\":");
            self.iri(graph);
        }
        self.out.push('}');
        Ok(())
    }

    fn declaration(&mut self, entity: &Entity) {
        self.open(match entity.kind() {
            EntityKind::Class => Construct::Class,
            EntityKind::Datatype => Construct::Datatype,
            EntityKind::ObjectProperty => Construct::ObjectProperty,
            EntityKind::DataProperty => Construct::DataProperty,
            EntityKind::AnnotationProperty => Construct::AnnotationProperty,
            EntityKind::NamedIndividual => Construct::NamedIndividual,
        });
        self.iri(entity.iri());
    }

    fn characteristic(
        &mut self,
        construct: Construct,
        property: &ObjectPropertyExpression,
    ) -> Rendered {
        self.open(construct);
        self.object_property(property)
    }

    /// Write the key and the arguments, without the closing bracket, of an
    /// axiom whose arguments are an array.
    fn arguments(&mut self, axiom: &Axiom) -> Rendered {
        match axiom {
            Axiom::SubClassOf {
                sub_class,
                super_class,
                ..
            } => {
                self.open_array(Construct::SubClassOf);
                self.class_expression(sub_class)?;
                self.comma();
                self.class_expression(super_class)
            }
            Axiom::EquivalentClasses { classes, .. } => {
                self.open_array(Construct::EquivalentClasses);
                self.set(classes, 2, Self::class_expression)
            }
            Axiom::DisjointClasses { classes, .. } => {
                self.open_array(Construct::DisjointClasses);
                self.set(classes, 2, Self::class_expression)
            }
            Axiom::DisjointUnion { class, classes, .. } => {
                self.open_array(Construct::DisjointUnion);
                self.iri(class);
                self.comma();
                self.set(classes, 2, Self::class_expression)
            }
            Axiom::HasKey {
                class, properties, ..
            } => {
                self.open_array(Construct::HasKey);
                self.class_expression(class)?;
                self.key(properties)
            }
            Axiom::SameIndividual { individuals, .. } => {
                self.open_array(Construct::SameIndividual);
                self.set(individuals, 2, Self::individual)
            }
            Axiom::DifferentIndividuals { individuals, .. } => {
                self.open_array(Construct::DifferentIndividuals);
                self.set(individuals, 2, Self::individual)
            }
            Axiom::ClassAssertion {
                class, individual, ..
            } => {
                self.open_array(Construct::ClassAssertion);
                self.class_expression(class)?;
                self.comma();
                self.individual(individual)
            }
            Axiom::ObjectPropertyAssertion {
                property,
                source,
                target,
                ..
            } => self.link(Construct::ObjectPropertyAssertion, property, source, target),
            Axiom::NegativeObjectPropertyAssertion {
                property,
                source,
                target,
                ..
            } => self.link(
                Construct::NegativeObjectPropertyAssertion,
                property,
                source,
                target,
            ),
            Axiom::DataPropertyAssertion {
                property,
                source,
                value,
                ..
            } => self.value(Construct::DataPropertyAssertion, property, source, value),
            Axiom::NegativeDataPropertyAssertion {
                property,
                source,
                value,
                ..
            } => self.value(
                Construct::NegativeDataPropertyAssertion,
                property,
                source,
                value,
            ),
            Axiom::AnnotationAssertion {
                property,
                subject,
                value,
                ..
            } => {
                self.open_array(Construct::AnnotationAssertion);
                self.iri(property);
                self.comma();
                self.annotation_subject(subject)?;
                self.comma();
                self.annotation_value(value)
            }
            _ => self.property_axiom(axiom),
        }
    }

    /// Axioms about properties whose arguments are an array.
    fn property_axiom(&mut self, axiom: &Axiom) -> Rendered {
        match axiom {
            Axiom::SubObjectPropertyOf {
                sub_property,
                super_property,
                ..
            } => {
                self.open_array(Construct::SubObjectPropertyOf);
                self.sub_property(sub_property)?;
                self.comma();
                self.object_property(super_property)
            }
            Axiom::EquivalentObjectProperties { properties, .. } => {
                self.open_array(Construct::EquivalentObjectProperties);
                self.set(properties, 2, Self::object_property)
            }
            Axiom::DisjointObjectProperties { properties, .. } => {
                self.open_array(Construct::DisjointObjectProperties);
                self.set(properties, 2, Self::object_property)
            }
            Axiom::InverseObjectProperties { properties, .. } => {
                self.open_array(Construct::InverseObjectProperties);
                self.set(properties.as_slice(), 2, Self::object_property)
            }
            Axiom::ObjectPropertyDomain {
                property, domain, ..
            } => {
                self.open_array(Construct::ObjectPropertyDomain);
                self.object_property(property)?;
                self.comma();
                self.class_expression(domain)
            }
            Axiom::ObjectPropertyRange {
                property, range, ..
            } => {
                self.open_array(Construct::ObjectPropertyRange);
                self.object_property(property)?;
                self.comma();
                self.class_expression(range)
            }
            Axiom::EquivalentDataProperties { properties, .. } => {
                self.open_array(Construct::EquivalentDataProperties);
                self.set(properties, 2, Self::iri_item)
            }
            Axiom::DisjointDataProperties { properties, .. } => {
                self.open_array(Construct::DisjointDataProperties);
                self.set(properties, 2, Self::iri_item)
            }
            Axiom::DataPropertyDomain {
                property, domain, ..
            } => {
                self.open_array(Construct::DataPropertyDomain);
                self.iri(property);
                self.comma();
                self.class_expression(domain)
            }
            Axiom::DataPropertyRange {
                property, range, ..
            } => {
                self.open_array(Construct::DataPropertyRange);
                self.iri(property);
                self.comma();
                self.data_range(range.as_data_range(), 1)
            }
            Axiom::DatatypeDefinition {
                datatype, range, ..
            } => {
                self.open_array(Construct::DatatypeDefinition);
                self.iri(datatype);
                self.comma();
                self.data_range(range, 1)
            }
            _ => {
                self.iri_pair(axiom);
                Ok(())
            }
        }
    }

    /// Axioms with two IRIs.
    fn iri_pair(&mut self, axiom: &Axiom) {
        let (construct, first, second) = match axiom {
            Axiom::SubDataPropertyOf {
                sub_property,
                super_property,
                ..
            } => (Construct::SubDataPropertyOf, sub_property, super_property),
            Axiom::SubAnnotationPropertyOf {
                sub_property,
                super_property,
                ..
            } => (
                Construct::SubAnnotationPropertyOf,
                sub_property,
                super_property,
            ),
            Axiom::AnnotationPropertyDomain {
                property, domain, ..
            } => (Construct::AnnotationPropertyDomain, property, domain),
            Axiom::AnnotationPropertyRange {
                property, range, ..
            } => (Construct::AnnotationPropertyRange, property, range),
            _ => unreachable!("every other axiom is matched before"),
        };
        self.open_array(construct);
        self.iri(first);
        self.comma();
        self.iri(second);
    }

    fn iri_item(&mut self, iri: &Iri<String>) -> Rendered {
        self.iri(iri);
        Ok(())
    }

    fn sub_property(&mut self, property: &SubObjectPropertyExpression) -> Rendered {
        match property {
            SubObjectPropertyExpression::Property(property) => self.object_property(property),
            SubObjectPropertyExpression::Chain(chain) => {
                self.open_array(Construct::ObjectPropertyChain);
                self.list(chain.as_slice(), Self::object_property)?;
                self.out.push_str("]}");
                Ok(())
            }
        }
    }

    /// The two lists of a key, each after its comma.
    fn key(&mut self, properties: &KeyProperties) -> Rendered {
        self.out.push_str(",[");
        self.set(properties.object_properties(), 0, Self::object_property)?;
        self.out.push_str("],[");
        self.set(properties.data_properties(), 0, Self::iri_item)?;
        self.out.push(']');
        Ok(())
    }

    fn link(
        &mut self,
        construct: Construct,
        property: &ObjectPropertyExpression,
        source: &Individual,
        target: &Individual,
    ) -> Rendered {
        self.open_array(construct);
        self.object_property(property)?;
        self.comma();
        self.individual(source)?;
        self.comma();
        self.individual(target)
    }

    fn value(
        &mut self,
        construct: Construct,
        property: &Iri<String>,
        source: &Individual,
        value: &OwlLiteral,
    ) -> Rendered {
        self.open_array(construct);
        self.iri(property);
        self.comma();
        self.individual(source)?;
        self.comma();
        self.literal(value);
        Ok(())
    }
}
