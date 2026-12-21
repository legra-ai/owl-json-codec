//! Canonical numbers for the labels of a document.
//!
//! Neither the labels nor the lines of a document need fit in memory, so
//! every table is a sort. Most documents have no tied individuals and need
//! only the first three steps:
//!
//! 1. [`FirstDegree`] collects the views that each label has of its lines.
//! 2. [`FirstDegree::finish`] hashes them, numbers the unique hashes and brings
//!    the result back to the lines.
//! 3. Lines without tied individuals are final.
//! 4. [`Ties`] divides the tied individuals into clusters, orders one cluster
//!    at a time in memory, and numbers the clusters.

use std::iter::zip;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sort_governor::{SortOutput, SortSession, SorterHandle};

use super::{
    CanonicalLimits,
    hasher::ListHasher,
    line::Line,
    sorts::session,
    states::{State, StatedLine},
    template::Template,
    ties::{OrderedLines, Ties},
    token::{Digest, Token},
    work::Work,
};
use crate::WriteError;

/// The view that a label has of one of its lines.
#[derive(Serialize, Deserialize)]
struct FirstView {
    label: String,
    view: String,
}

/// Where a label occurs: the line, and its number in that line.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Place {
    line: u64,
    index: usize,
}

/// The views of all labels, and the lines they come from.
pub(super) struct FirstDegree<'w> {
    sorter: &'w SorterHandle,
    views: SortSession<(String, String), FirstView>,
    places: SortSession<(String, Place), (String, Place)>,
    lines: SortSession<u64, (u64, Template)>,
    labels: u64,
    limits: CanonicalLimits,
    work: Work,
}

/// All lines with the states of their labels, in the order of their numbers.
pub(super) struct StatedLines<'w> {
    lines: SortOutput<(u64, Template)>,
    states: SortOutput<(Place, State)>,
    ties: Ties<'w>,
}

impl<'w> FirstDegree<'w> {
    /// Expect about `labels` labels in all lines together.
    pub(super) async fn new(
        sorter: &'w SorterHandle,
        limits: CanonicalLimits,
        labels: u64,
    ) -> Result<Self, WriteError> {
        Ok(Self {
            sorter,
            views: session(sorter, labels, 256, "owl-json-views").await?,
            places: session(sorter, labels, 128, "owl-json-places").await?,
            lines: session(sorter, labels, 512, "owl-json-labelled-lines").await?,
            labels: 0,
            limits,
            work: Work::new(&limits),
        })
    }

    /// Add line `number`, which mentions an anonymous individual.
    pub(super) async fn add(&mut self, number: u64, line: Line) -> Result<(), WriteError> {
        let Line { template, labels } = line;
        self.work.allow(template.text.len(), &self.limits);
        let views = template
            .fill(&vec![Token::Other; labels.len()])
            .views(labels.len());
        self.work.count(views.work);
        for (index, (label, view)) in zip(labels, views.views).enumerate() {
            let place = Place {
                line: number,
                index,
            };
            let retained = 2 * (label.len() + size_of::<(String, Place)>());
            let key = (label.clone(), place);
            self.places
                .push_with_size(key.clone(), key, retained)
                .await?;
            let retained = 2 * (label.len() + view.len() + size_of::<FirstView>());
            let key = (label.clone(), view.clone());
            self.views
                .push_with_size(key, FirstView { label, view }, retained)
                .await?;
            self.labels += 1;
        }
        let retained = template.retained() + 2 * size_of::<u64>();
        self.lines
            .push_with_size(number, (number, template), retained)
            .await?;
        self.work.pause().await;
        Ok(())
    }

    /// Hash the views of each label and number the unique hashes.
    pub(super) async fn finish(mut self) -> Result<StatedLines<'w>, WriteError> {
        self.work.check()?;
        let (states, labelled) = self.states().await?;
        let states = self.join(states).await?;
        Ok(StatedLines {
            lines: self.lines.finish().await?,
            states,
            ties: Ties::new(self.sorter, self.limits, self.work, labelled),
        })
    }

    /// The labels by their first-degree hashes.
    async fn hashes(&mut self) -> Result<SortOutput<(Digest, String)>, WriteError> {
        let mut hashes = session(self.sorter, self.labels, 256, "owl-json-hashes").await?;
        let mut current: Option<(String, ListHasher)> = None;
        let mut views = self.views.finish().await?;
        loop {
            let next = views.next().await.transpose()?;
            let same =
                matches!((&next, &current), (Some(next), Some((label, _))) if next.label == *label);
            if !same && let Some((label, hasher)) = current.take() {
                let hash = hasher.finish();
                let retained = 2 * (label.len() + size_of::<(Digest, String)>());
                hashes
                    .push_with_size((hash, label.clone()), (hash, label), retained)
                    .await?;
            }
            let Some(FirstView { label, view }) = next else {
                return Ok(hashes.finish().await?);
            };
            current
                .get_or_insert_with(|| (label, ListHasher::default()))
                .1
                .push(&view);
        }
    }

    /// The state of each label, by label, and the number of unique hashes.
    async fn states(&mut self) -> Result<(SortOutput<(String, State)>, u64), WriteError> {
        let mut hashes = self.hashes().await?;
        let mut states = session(self.sorter, self.labels, 256, "owl-json-states").await?;
        let (mut labelled, mut tied) = (0, 0);
        let mut previous = None;
        let mut current = hashes.next().await.transpose()?;
        while let Some((hash, label)) = current {
            let next = hashes.next().await.transpose()?;
            let shared =
                previous == Some(hash) || next.as_ref().is_some_and(|(next, _)| *next == hash);
            let state = if shared {
                tied += 1;
                State::Tied { ordinal: tied - 1 }
            } else {
                labelled += 1;
                State::Labelled(labelled - 1)
            };
            let retained = 2 * label.len() + size_of::<(String, String, State)>();
            states
                .push_with_size(label.clone(), (label, state), retained)
                .await?;
            previous = Some(hash);
            current = next;
        }
        Ok((states.finish().await?, labelled))
    }

    /// Bring the states of the labels to the places where they occur.
    async fn join(
        &mut self,
        mut states: SortOutput<(String, State)>,
    ) -> Result<SortOutput<(Place, State)>, WriteError> {
        let mut found = session(self.sorter, self.labels, 128, "owl-json-stated-places").await?;
        let mut current: Option<(String, State)> = None;
        let mut places = self.places.finish().await?;
        while let Some(place) = places.next().await {
            let (label, place) = place?;
            if current.as_ref().is_none_or(|(known, _)| *known != label) {
                current = states.next().await.transpose()?;
            }
            let (known, state) = current.as_ref().expect("every label has a state");
            debug_assert_eq!(*known, label);
            found.push(place, (place, *state)).await?;
        }
        Ok(found.finish().await?)
    }
}

impl<'w> StatedLines<'w> {
    /// The next final line with its number. Lines that mention tied
    /// individuals are kept for [`Self::ties`].
    pub(super) async fn next(&mut self) -> Result<Option<(u64, String)>, WriteError> {
        while let Some(line) = self.lines.next().await {
            let (number, template) = line?;
            let labels = template.labels();
            let mut states = Vec::with_capacity(labels);
            for _ in 0..labels {
                let state = self.states.next().await.transpose()?;
                let (place, state) = state.expect("every place has a state");
                debug_assert_eq!(place.line, number);
                states.push(state);
            }
            let line = StatedLine {
                number,
                template,
                states,
            };
            if line.tied().next().is_none() {
                return Ok(Some((number, line.finish(0))));
            }
            self.ties.add(line).await?;
        }
        Ok(None)
    }

    /// The remaining lines, once [`Self::next`] has returned `None`.
    pub(super) async fn ties(self) -> Result<Option<OrderedLines>, WriteError> {
        self.ties.order().await
    }
}
