//! The graphs a flattening reader merges.

use std::collections::HashSet;

use iri_rfc3987::Iri;

use crate::{AxiomGraph, FlattenedGraphs, LimitKind, Limits};

/// The distinct graphs seen so far.
#[derive(Default)]
pub(super) struct GraphCount {
    // bounded: limited by `Limits::graphs` and `Limits::graph_bytes`.
    named: HashSet<Iri<String>>,
    /// The bytes of all names together.
    bytes: usize,
    default: bool,
}

impl GraphCount {
    /// Count `graph`, which one more axiom names.
    pub(super) fn add(&mut self, graph: AxiomGraph, limits: &Limits) -> Result<(), LimitKind> {
        let AxiomGraph::Named(graph) = graph else {
            self.default = true;
            return Ok(());
        };
        if self.named.contains(&graph) {
            return Ok(());
        }
        let limit = limits.graphs;
        if self.named.len() >= limit {
            return Err(LimitKind::Graphs { limit });
        }
        let limit = limits.graph_bytes;
        let bytes = self.bytes.saturating_add(graph.as_str().len());
        if bytes > limit {
            return Err(LimitKind::GraphBytes { limit });
        }
        self.bytes = bytes;
        self.named.insert(graph);
        Ok(())
    }

    pub(super) fn flattened(&self) -> FlattenedGraphs {
        FlattenedGraphs {
            named: self.named.len(),
            default: self.default,
        }
    }
}
