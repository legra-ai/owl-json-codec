//! One axiom of a document and the graph that holds it.

use iri_rfc3987::Iri;
use owl_structural_model::Axiom;

/// The graph that holds an axiom, under the named-graph extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxiomGraph {
    /// The default graph: the axiom has no `graph` member.
    #[default]
    Default,
    /// A named graph.
    Named(Iri<String>),
}

/// An axiom and the graph that holds it.
///
/// The graph is [`AxiomGraph::Default`] unless the reader preserves graphs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AxiomEntry {
    // Boxed: an axiom is hundreds of bytes inline, and entries are moved and collected.
    axiom: Box<Axiom>,
    graph: AxiomGraph,
}

impl AxiomEntry {
    /// An axiom in `graph`.
    #[must_use]
    pub fn new(axiom: Axiom, graph: AxiomGraph) -> Self {
        Self {
            axiom: Box::new(axiom),
            graph,
        }
    }

    /// The axiom.
    #[must_use]
    pub fn axiom(&self) -> &Axiom {
        &self.axiom
    }

    /// The graph that holds the axiom.
    #[must_use]
    pub fn graph(&self) -> &AxiomGraph {
        &self.graph
    }

    /// The axiom, without its graph.
    #[must_use]
    pub fn into_axiom(self) -> Axiom {
        *self.axiom
    }

    /// The axiom and its graph.
    #[must_use]
    pub fn into_parts(self) -> (Axiom, AxiomGraph) {
        (*self.axiom, self.graph)
    }

    /// Take the graph out, leaving the axiom in the default graph.
    pub(crate) fn take_graph(&mut self) -> AxiomGraph {
        std::mem::take(&mut self.graph)
    }
}

impl From<Axiom> for AxiomEntry {
    fn from(axiom: Axiom) -> Self {
        Self::new(axiom, AxiomGraph::Default)
    }
}
