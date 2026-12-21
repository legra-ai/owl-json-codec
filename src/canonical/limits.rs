//! What the canonical writer may spend on anonymous individuals.

use thiserror::Error;

/// The limits of a [`CanonicalWriter`](crate::CanonicalWriter) on labelling
/// anonymous individuals. Exceeding one is error `E23`.
///
/// They bound time and memory, and never change the result: the writer gives
/// the one canonical form or an error. Whether it fails does not depend on the
/// labels or on the order of the input, so labels never count. Documents
/// without anonymous individuals are not affected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanonicalLimits {
    /// The work every document may take, in bytes of text that is hashed or
    /// compared.
    pub work: u64,
    /// The additional work for each byte of the lines that mention anonymous
    /// individuals.
    pub work_per_byte: u64,
    /// The memory for one cluster of tied individuals: individuals that only
    /// their neighbours can tell apart, with the axioms that mention them. A
    /// cluster is held in memory while it is labelled, one at a time. All
    /// else is sorted on disk when it is large.
    ///
    /// The writer counts about 150 bytes for each axiom, 150 for each
    /// individual that it mentions, and the text once for all axioms that
    /// differ only in their individuals. Two people who know each other can
    /// then have 200,000 contacts each, or 100,000 with an address and a city
    /// each, within the default of 256 MiB.
    pub cluster_bytes: usize,
}

impl Default for CanonicalLimits {
    fn default() -> Self {
        Self {
            work: 1 << 28,
            work_per_byte: 64,
            cluster_bytes: 256 << 20,
        }
    }
}

/// The limit that labelling anonymous individuals exceeded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum LabellingLimit {
    /// See [`CanonicalLimits::work`].
    #[error("more work than {limit} bytes of text")]
    Work {
        /// The limit for this document.
        limit: u64,
    },
    /// See [`CanonicalLimits::cluster_bytes`].
    #[error("a cluster of tied individuals larger than {limit} bytes")]
    ClusterBytes {
        /// The limit.
        limit: usize,
    },
}
