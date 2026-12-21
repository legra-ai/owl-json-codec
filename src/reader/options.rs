//! How to read a document.

use memory_budget::reader::{MemoryBudget, MemoryBudgetError};

use super::plan::MemoryPlan;
use crate::{DocumentForm, Limits};

/// What to do with a document that declares the `graph` extension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphHandling {
    /// Reject the document at its header, with error `E21`.
    #[default]
    Reject,
    /// Drop the graphs and read their union as one ontology. The reader
    /// reports notice `N01` at the end of the document.
    Flatten,
    /// Report each axiom with its graph.
    Preserve,
}

/// The options of a reader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadOptions {
    graphs: GraphHandling,
    form: Option<DocumentForm>,
    limits: Limits,
    memory: MemoryPlan,
}

impl ReadOptions {
    /// The smallest memory budget: 512 bytes.
    pub const MINIMUM_MEMORY_BUDGET: MemoryBudget = MemoryPlan::MINIMUM;
    /// The default memory budget: 64 KiB.
    pub const DEFAULT_MEMORY_BUDGET: MemoryBudget = MemoryPlan::DEFAULT;

    /// Choose what happens to named graphs.
    #[must_use]
    pub fn with_graphs(mut self, graphs: GraphHandling) -> Self {
        self.graphs = graphs;
        self
    }

    /// Accept only `form`, for example because a media type states it.
    /// Without this, the reader accepts either form.
    #[must_use]
    pub fn with_form(mut self, form: DocumentForm) -> Self {
        self.form = Some(form);
        self
    }

    /// Replace the resource limits.
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// Set how many bytes the input buffer may take to read ahead. It starts
    /// at up to 8 KiB and doubles only while reads fill it. The budget
    /// changes speed and memory, never which axioms are read or when one is
    /// returned.
    ///
    /// It is not a cap on the reader's heap: a line, header or axiom that is
    /// longer makes the buffer grow, up to about twice
    /// [`Limits::line_bytes`].
    ///
    /// # Errors
    ///
    /// A budget below [`Self::MINIMUM_MEMORY_BUDGET`].
    pub fn with_memory_budget(mut self, budget: MemoryBudget) -> Result<Self, MemoryBudgetError> {
        self.memory = MemoryPlan::try_new(budget)?;
        Ok(self)
    }

    pub(super) fn memory(&self) -> MemoryPlan {
        self.memory
    }

    /// What happens to named graphs.
    #[must_use]
    pub fn graphs(&self) -> GraphHandling {
        self.graphs
    }

    /// The only form accepted, if one is set.
    #[must_use]
    pub fn form(&self) -> Option<DocumentForm> {
        self.form
    }

    /// The resource limits.
    #[must_use]
    pub fn limits(&self) -> &Limits {
        &self.limits
    }
}
