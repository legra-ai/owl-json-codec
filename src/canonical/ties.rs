//! Numbers for tied individuals.
//!
//! [`Ties`] divides the tied individuals into clusters, orders one cluster at
//! a time in memory, and numbers the clusters.

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sort_governor::{SortOutput, SortSession, SorterHandle};

use super::{
    CanonicalLimits, LabellingLimit, cluster::Cluster, components::Edges, search::Order,
    sorts::session, states::StatedLine, work::Work,
};
use crate::{WriteError, render::Digest};

/// The lines that mention tied individuals.
pub(super) struct Ties<'w> {
    sorter: &'w SorterHandle,
    limits: CanonicalLimits,
    work: Work,
    /// The number of labels that are not tied.
    labelled: u64,
    lines: Option<TiedLines>,
}

struct TiedLines {
    /// By their least tied individual.
    lines: SortSession<(u64, u64), StatedLine>,
    edges: Edges,
}

/// The lines of all clusters with the number at which each cluster starts.
pub(super) struct OrderedLines {
    lines: SortOutput<(u64, StatedLine)>,
    bases: SortOutput<(u64, u64)>,
    current: Option<(u64, u64)>,
}

/// The place of a cluster among the clusters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Rank {
    hash: Digest,
    cluster: u64,
}

impl<'w> Ties<'w> {
    pub(super) fn new(
        sorter: &'w SorterHandle,
        limits: CanonicalLimits,
        work: Work,
        labelled: u64,
    ) -> Self {
        Self {
            sorter,
            limits,
            work,
            labelled,
            lines: None,
        }
    }

    pub(super) async fn add(&mut self, line: StatedLine) -> Result<(), WriteError> {
        let tied = match &mut self.lines {
            Some(lines) => lines,
            none => none.insert(TiedLines {
                lines: session(self.sorter, 0, 0, "owl-json-tied-lines").await?,
                edges: Edges::new(self.sorter, 0).await?,
            }),
        };
        let least = line.tied().min().expect("the line has a tied individual");
        for other in line.tied().filter(|&other| other != least) {
            tied.edges.connect(least, other).await?;
        }
        let retained = line.retained() + size_of::<(u64, u64)>();
        tied.lines
            .push_with_size((least, line.number), line, retained)
            .await?;
        Ok(())
    }

    /// The lines by cluster.
    async fn clusters(
        &mut self,
        mut tied: TiedLines,
    ) -> Result<SortOutput<(u64, StatedLine)>, WriteError> {
        let mut components = tied.edges.components(self.sorter).await?;
        let mut clusters = session(self.sorter, 0, 0, "owl-json-clusters").await?;
        let mut lines = tied.lines.finish().await?;
        while let Some(line) = lines.next().await {
            let line = line?;
            let least = line.tied().min().expect("the line has a tied individual");
            let cluster = components.of(least).await?;
            Self::push(&mut clusters, cluster, line).await?;
        }
        Ok(clusters.finish().await?)
    }

    async fn push(
        session: &mut SortSession<(u64, u64), (u64, StatedLine)>,
        cluster: u64,
        line: StatedLine,
    ) -> Result<(), WriteError> {
        let retained = line.retained() + size_of::<(u64, u64, u64)>();
        session
            .push_with_size((cluster, line.number), (cluster, line), retained)
            .await?;
        Ok(())
    }

    /// Order the members of every cluster, and then the clusters.
    pub(super) async fn order(mut self) -> Result<Option<OrderedLines>, WriteError> {
        let Some(tied) = self.lines.take() else {
            return Ok(None);
        };
        let mut clusters = self.clusters(tied).await?;
        let mut placed = session(self.sorter, 0, 0, "owl-json-placed-lines").await?;
        let mut ranks: SortSession<Rank, (u64, u64)> =
            session(self.sorter, 0, 0, "owl-json-ranks").await?;
        let mut next = clusters.next().await.transpose()?;
        while let Some((cluster, line)) = next.take() {
            // bounded: `CanonicalLimits::cluster_bytes`.
            let mut lines = Vec::new();
            let mut bytes = 0;
            let mut current = Some(line);
            while let Some(line) = current {
                bytes += line.retained();
                if bytes > self.limits.cluster_bytes {
                    let limit = self.limits.cluster_bytes;
                    return Err(LabellingLimit::ClusterBytes { limit }.into());
                }
                lines.push(line);
                next = clusters.next().await.transpose()?;
                current = next
                    .take_if(|(found, _)| *found == cluster)
                    .map(|(_, line)| line);
            }
            let lines = Cluster::new(lines, &mut self.work).await?;
            let order = Order::of(&lines, &mut self.work).await?;
            let rank = Rank {
                hash: order.hash,
                cluster,
            };
            ranks
                .push(rank, (cluster, order.members.len() as u64))
                .await?;
            for line in lines.placed(&order.members) {
                Self::push(&mut placed, cluster, line).await?;
            }
        }

        let mut bases = session(self.sorter, 0, 0, "owl-json-bases").await?;
        let mut base = self.labelled;
        let mut ranks = ranks.finish().await?;
        while let Some(rank) = ranks.next().await {
            let (cluster, members) = rank?;
            bases.push(cluster, (cluster, base)).await?;
            base += members;
        }
        Ok(Some(OrderedLines {
            lines: placed.finish().await?,
            bases: bases.finish().await?,
            current: None,
        }))
    }
}

impl OrderedLines {
    /// The next final line with its number.
    pub(super) async fn next(&mut self) -> Result<Option<(u64, String)>, WriteError> {
        let Some((cluster, line)) = self.lines.next().await.transpose()? else {
            return Ok(None);
        };
        if self.current.is_none_or(|(known, _)| known != cluster) {
            self.current = self.bases.next().await.transpose()?;
        }
        let (known, base) = self.current.expect("every cluster has a base");
        debug_assert_eq!(known, cluster);
        Ok(Some((line.number, line.finish(base)?)))
    }
}
