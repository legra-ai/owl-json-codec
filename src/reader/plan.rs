//! The sizes the caller's memory budget allows the input buffer.

use memory_budget::reader::{MemoryBudget, MemoryBudgetError};

/// How large the input buffer starts and how far it may grow for speed, in
/// bytes. A longer line or axiom makes it grow further.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MemoryPlan {
    first_input: usize,
    max_input: usize,
}

impl MemoryPlan {
    /// The smallest budget.
    pub(super) const MINIMUM: MemoryBudget = MemoryBudget::new(512);
    /// The budget of a reader that was given none.
    pub(super) const DEFAULT: MemoryBudget = MemoryBudget::new(64 * 1024);
    /// The largest first buffer, so that a small document or a slow source
    /// never pays for a large budget.
    const FIRST_INPUT: usize = 8 * 1024;

    /// Plan for `budget`, refused below [`Self::MINIMUM`]. The input buffer
    /// is the reader's only working buffer, so it gets all of it.
    pub(super) fn try_new(budget: MemoryBudget) -> Result<Self, MemoryBudgetError> {
        Ok(Self::of(budget.at_least(Self::MINIMUM)?))
    }

    fn of(budget: MemoryBudget) -> Self {
        Self {
            first_input: budget.bytes().min(Self::FIRST_INPUT),
            max_input: budget.bytes(),
        }
    }

    /// The first size of the buffer.
    pub(super) fn first_input(self) -> usize {
        self.first_input
    }

    /// The size up to which reads that fill the buffer double it.
    pub(super) fn max_input(self) -> usize {
        self.max_input
    }
}

impl Default for MemoryPlan {
    fn default() -> Self {
        Self::of(Self::DEFAULT)
    }
}

#[cfg(test)]
mod tests {
    use super::{MemoryBudget, MemoryPlan};

    fn sizes(budget: usize) -> (usize, usize) {
        let plan = MemoryPlan::try_new(MemoryBudget::new(budget)).unwrap();
        (plan.first_input(), plan.max_input())
    }

    #[test]
    fn a_budget_below_the_minimum_is_refused() {
        let error = MemoryPlan::try_new(MemoryBudget::new(511)).unwrap_err();
        assert_eq!(error.requested().bytes(), 511);
        assert_eq!(error.minimum(), MemoryPlan::MINIMUM);
    }

    #[test]
    fn the_whole_budget_goes_to_the_input_buffer() {
        assert_eq!(sizes(512), (512, 512));
        assert_eq!(sizes(8192), (8192, 8192));
        assert_eq!(sizes(1 << 20), (8192, 1 << 20));
        let default = MemoryPlan::try_new(MemoryPlan::DEFAULT).unwrap();
        assert_eq!(default, MemoryPlan::default());
    }
}
