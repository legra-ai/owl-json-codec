//! Axiom objects and their `annotations` and `graph` members.

use owl_structural_model::{Axiom, AxiomAnnotations, Entity, EntityKind};

use super::{
    Parser,
    parser::{ANNOTATIONS, GRAPH},
};
use crate::{
    AxiomEntry, AxiomGraph, Construct, ConstructFamily, ErrorKind, GraphFault, JsonFault,
    LineFault,
    json::{Fault, Parsed, ValueKind, WithinPath},
};

/// An axiom that was read, and where it names its graph.
pub(crate) struct Placed {
    pub(crate) entry: AxiomEntry,
    /// The offset of the graph's name, or 0 for the default graph.
    pub(crate) graph_at: usize,
}

/// Where an axiom object stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AxiomPlace {
    /// Alone on a line.
    Line,
    /// In the `axioms` array.
    Element,
}

impl Parser<'_> {
    /// Read one axiom object with its graph.
    pub(crate) fn axiom_entry(&mut self, place: AxiomPlace) -> Parsed<Placed> {
        if place == AxiomPlace::Line {
            match self.cursor.value_kind()? {
                ValueKind::Object => {}
                ValueKind::Forbidden(value) => return Err(self.cursor.fault(value)),
                ValueKind::String | ValueKind::Array => {
                    return Err(self.cursor.fault(LineFault::NotAnObject));
                }
            }
        }
        let construct = self
            .open_construct(|construct| {
                matches!(
                    construct.family(),
                    ConstructFamily::Axiom | ConstructFamily::Declaration
                )
            })
            .map_err(|fault| Self::second_header(fault, place))?;
        let axiom = match Self::entity_kind(construct) {
            Some(kind) => {
                let iri = self.iri().at_member(construct.name())?;
                Axiom::declaration(Entity::new(kind, iri))
            }
            None => self.axiom(construct)?,
        };
        self.axiom_members(construct, axiom)
    }

    /// An object on an axiom line that starts with `owlJson` is a header.
    fn second_header(mut fault: Box<Fault>, place: AxiomPlace) -> Box<Fault> {
        let header = matches!(
            &fault.kind,
            ErrorKind::Construct(crate::ConstructFault::Unknown(name)) if &**name == "owlJson"
        );
        if header && place == AxiomPlace::Line {
            fault.kind = LineFault::SecondHeader.into();
        }
        fault
    }

    fn entity_kind(construct: Construct) -> Option<EntityKind> {
        Some(match construct {
            Construct::Class => EntityKind::Class,
            Construct::Datatype => EntityKind::Datatype,
            Construct::ObjectProperty => EntityKind::ObjectProperty,
            Construct::DataProperty => EntityKind::DataProperty,
            Construct::AnnotationProperty => EntityKind::AnnotationProperty,
            Construct::NamedIndividual => EntityKind::NamedIndividual,
            _ => return None,
        })
    }

    /// The members after the construct key.
    fn axiom_members(&mut self, construct: Construct, axiom: Axiom) -> Parsed<Placed> {
        let mut annotations = None;
        let mut graph = None;
        let mut graph_at = 0;
        while let Some(member) = self.cursor.next_member(false)? {
            let kind = match &*member.name {
                ANNOTATIONS if annotations.is_none() => {
                    self.cursor.colon()?;
                    annotations = Some(self.annotations().at_member(ANNOTATIONS)?);
                    continue;
                }
                GRAPH if !self.context.graphs => GraphFault::Undeclared.into(),
                GRAPH if graph.is_none() => {
                    self.cursor.colon()?;
                    graph = Some(self.iri().at_member(GRAPH)?);
                    graph_at = self.cursor.string_start();
                    continue;
                }
                name @ (ANNOTATIONS | GRAPH) => JsonFault::DuplicateMember(name.into()).into(),
                name => Self::unexpected_member(construct, name),
            };
            return Err(Fault::new(member.at, kind));
        }
        let axiom = match annotations {
            Some(annotations) => axiom.with_annotations(AxiomAnnotations::new(annotations)),
            None => axiom,
        };
        let graph = graph.map_or(AxiomGraph::Default, AxiomGraph::Named);
        Ok(Placed {
            entry: AxiomEntry::new(axiom, graph),
            graph_at,
        })
    }

    /// Check that nothing follows the object on its line.
    pub(crate) fn end_of_line(&mut self) -> Parsed<()> {
        match self.cursor.peek_or_end()? {
            None => Ok(()),
            Some(_) => {
                self.cursor.value_kind()?;
                Err(self.cursor.fault(LineFault::SecondValue))
            }
        }
    }
}
