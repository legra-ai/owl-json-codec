//! Connected components of a graph that need not fit in memory.
//!
//! This is the alternation of large-star and small-star steps of Kiveris and
//! others, *Connected Components in MapReduce and Beyond* (2014). Each step is
//! one sort. The number of steps grows with the logarithm of the size.

use futures_util::StreamExt;
use sort_governor::{SortOutput, SortSession, SortSpec, SorterHandle};

use crate::WriteError;

/// A pair of connected nodes.
type Edge = (u64, u64);

/// The edges of a graph, without duplicates and in sorted order.
pub(super) struct Edges {
    session: SortSession<Edge, Edge>,
    count: u64,
}

/// The least node of the component of each node, for nodes asked in ascending
/// order.
pub(super) struct Components {
    /// Each node with the least node of its component, except the least
    /// nodes themselves.
    stars: SortOutput<Edge>,
    next: Option<Edge>,
}

/// Which step comes next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Connect the greater neighbours of each node to its least neighbour.
    Large,
    /// Connect the lesser neighbours of each node to the least of them.
    Small,
}

impl Edges {
    pub(super) async fn new(sorter: &SorterHandle, estimate: u64) -> Result<Self, WriteError> {
        let row = 2 * size_of::<Edge>() as u64;
        let spec = SortSpec::new(estimate, estimate.saturating_mul(row));
        let spec = spec.with_dedup(true).labelled("owl-json-edges");
        Ok(Self {
            session: sorter.submit(spec).await?.into_session(true),
            count: 0,
        })
    }

    async fn push(&mut self, edge: Edge) -> Result<(), WriteError> {
        self.count += 1;
        self.session.push(edge, edge).await?;
        Ok(())
    }

    /// Connect two different nodes.
    pub(super) async fn connect(&mut self, one: u64, other: u64) -> Result<(), WriteError> {
        self.push((one, other)).await?;
        self.push((other, one)).await
    }

    /// Find the components.
    pub(super) async fn components(
        mut self,
        sorter: &SorterHandle,
    ) -> Result<Components, WriteError> {
        let mut step = Step::Large;
        let mut unchanged = 0;
        loop {
            let (next, changed) = self.step(step, sorter).await?;
            self = next;
            unchanged = if changed { 0 } else { unchanged + 1 };
            if unchanged >= 2 && step == Step::Large {
                // The large step wrote every edge from the greater node.
                return Ok(Components {
                    stars: self.session.finish().await?,
                    next: None,
                });
            }
            step = match step {
                Step::Large => Step::Small,
                Step::Small => Step::Large,
            };
        }
    }

    /// A large step reads each edge in both directions, a small step from the
    /// greater node only. Each step writes what the next one reads.
    async fn step(mut self, step: Step, sorter: &SorterHandle) -> Result<(Self, bool), WriteError> {
        let mut found = Self::new(sorter, self.count).await?;
        let mut changed = false;
        let mut current: Option<Edge> = None;
        let mut edges = self.session.finish().await?;
        while let Some(edge) = edges.next().await {
            let (node, near) = edge?;
            // The neighbours come in order, so the first one is the least.
            let least = match current {
                Some((known, least)) if known == node => least,
                _ => node.min(near),
            };
            let is_first = current.is_none_or(|(known, _)| known != node);
            current = Some((node, least));
            match step {
                Step::Large if near > node => {
                    changed |= least != node;
                    found.push((near, least)).await?;
                }
                Step::Large => {}
                Step::Small if is_first => found.connect(node, least).await?,
                Step::Small => {
                    changed = true;
                    found.connect(near, least).await?;
                }
            }
        }
        Ok((found, changed))
    }
}

impl Components {
    /// The least node in the component of `node`.
    pub(super) async fn of(&mut self, node: u64) -> Result<u64, WriteError> {
        loop {
            if self.next.is_none() {
                self.next = self.stars.next().await.transpose()?;
            }
            match self.next {
                Some((found, _)) if found < node => self.next = None,
                Some((found, least)) if found == node => return Ok(least),
                _ => return Ok(node),
            }
        }
    }
}
