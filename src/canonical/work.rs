//! Counting the work of labelling.

use std::{future::poll_fn, task::Poll};

use super::{CanonicalLimits, LabellingLimit};
use crate::WriteError;

/// The work done for one document, against its limit.
///
/// The sum of all charges must not depend on the labels or on the order of the
/// input, because then neither does the outcome. So labels are never counted,
/// and work that ends early for some orders is charged in full.
#[derive(Debug)]
pub(super) struct Work {
    done: u64,
    limit: u64,
    /// The work at which the task last let others run.
    yielded: u64,
}

impl Work {
    /// Other tasks may run after this much work, which takes about a
    /// millisecond.
    const SLICE: u64 = 1 << 20;

    pub(super) fn new(limits: &CanonicalLimits) -> Self {
        Self {
            done: 0,
            limit: limits.work,
            yielded: 0,
        }
    }

    /// Allow the work for `bytes` more of the document.
    pub(super) fn allow(&mut self, bytes: usize, limits: &CanonicalLimits) {
        let more = limits.work_per_byte.saturating_mul(bytes as u64);
        self.limit = self.limit.saturating_add(more);
    }

    /// Count `bytes` of text, and check the limit later. While the limit can
    /// still grow, the order of the lines would matter.
    pub(super) fn count(&mut self, bytes: usize) {
        self.done = self.done.saturating_add(bytes as u64);
    }

    /// Count `bytes` of text.
    pub(super) fn charge(&mut self, bytes: usize) -> Result<(), WriteError> {
        self.count(bytes);
        self.check()
    }

    /// Whether the work is within its limit.
    pub(super) fn check(&self) -> Result<(), WriteError> {
        if self.done > self.limit {
            return Err(LabellingLimit::Work { limit: self.limit }.into());
        }
        Ok(())
    }

    /// Let other tasks run when this one has worked for a while.
    pub(super) async fn pause(&mut self) {
        if self.done - self.yielded < Self::SLICE {
            return;
        }
        self.yielded = self.done;
        let mut paused = false;
        poll_fn(|context| {
            if paused {
                return Poll::Ready(());
            }
            paused = true;
            context.waker().wake_by_ref();
            Poll::Pending
        })
        .await;
    }
}
