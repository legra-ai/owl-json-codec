//! The order of the members of one cluster.

use super::{
    cluster::Cluster,
    folding::Folding,
    note::{Entry, Hashed},
    part::{Next, Part},
    token::Digest,
    work::Work,
};
use crate::WriteError;

/// The order of a cluster's members, and the hash that orders clusters.
pub(super) struct Order {
    pub(super) hash: Digest,
    pub(super) members: Vec<usize>,
}

impl Order {
    /// Hash the cluster as one part without fixed individuals.
    ///
    /// The specification defines the hash of a part recursively. Here the
    /// parts have a stack of their own, because they can be nested deeper than
    /// the call stack allows.
    pub(super) async fn of(cluster: &Cluster, work: &mut Work) -> Result<Self, WriteError> {
        let mut folding = Folding::new(cluster, work).await?;
        // bounded: nested parts have fewer and fewer members of the cluster.
        let mut parts = vec![Part::new((0..cluster.len()).collect(), 0)];
        loop {
            folding.work.pause().await;
            let part = parts.last_mut().expect("the whole cluster is done last");
            match part.advance(&mut folding).await? {
                Next::Hash(part) => parts.push(part),
                Next::Done(hashed) => {
                    parts.pop();
                    let Some(outer) = parts.last_mut() else {
                        return Self::finish(hashed, &mut folding);
                    };
                    outer.receive(&mut folding, hashed);
                }
            }
        }
    }

    fn finish(hashed: Hashed, folding: &mut Folding<'_>) -> Result<Self, WriteError> {
        let members = folding.expand(&hashed.order);
        folding.work.charge(members.len() * size_of::<Entry>())?;
        debug_assert_eq!(members.len(), folding.cluster.len());
        Ok(Self {
            hash: hashed.hash,
            members,
        })
    }
}
