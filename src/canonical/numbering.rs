//! Numbering the labels of anonymous individuals by first occurrence.
//!
//! The labels of a document need not fit in memory, so no table of them is
//! kept. Three sorts do the work: by label, which shows where each label
//! first occurs; by that first place, which is the order of the numbers; and
//! by place again, which brings the numbers back to their lines.

use std::collections::HashMap;

use futures_util::StreamExt;
use sort_governor::{SortOutput, SortSession, SortSpec, SorterHandle};

use super::line::{Labelled, Numbered, Place};
use crate::{WriteError, render::Occurrence};

/// Collects every place where a label occurs.
pub(super) struct Numbering<'s> {
    sorter: &'s SorterHandle,
    by_label: SortSession<(String, Place), Labelled>,
    rows: u64,
    bytes: u64,
}

/// The numbers of all labels, line by line.
pub(super) struct LineNumbers {
    sorted: SortOutput<Numbered>,
    next: Option<Numbered>,
}

impl<'s> Numbering<'s> {
    /// Expect about `rows` labels.
    pub(super) async fn new(sorter: &'s SorterHandle, rows: u64) -> Result<Self, WriteError> {
        let estimate = SortSpec::new(rows, rows.saturating_mul(256));
        Ok(Self {
            sorter,
            by_label: sorter
                .submit(estimate.labelled("owl-json-labels"))
                .await?
                .into_session(false),
            rows: 0,
            bytes: 0,
        })
    }

    /// Add the labels of line `line`.
    pub(super) async fn add(&mut self, line: u64, labels: &[Occurrence]) -> Result<(), WriteError> {
        for (index, found) in labels.iter().enumerate() {
            let place = Place {
                line,
                index: index as u64,
            };
            let labelled = Labelled {
                label: found.label.clone(),
                place,
                tied: found.tied,
            };
            let retained = labelled.retained();
            self.rows += 1;
            self.bytes += retained as u64;
            self.by_label
                .push_with_size((found.label.clone(), place), labelled, retained)
                .await?;
        }
        Ok(())
    }

    /// Number every label.
    ///
    /// A label whose first place is tied with another place has no defined
    /// number: the order of the two places would depend on the old labels.
    pub(super) async fn finish(mut self) -> Result<LineNumbers, WriteError> {
        let estimate = || SortSpec::new(self.rows, self.bytes);
        let mut by_first: SortSession<(Place, Place), (Place, Labelled)> = self
            .sorter
            .submit(estimate().labelled("owl-json-first-places"))
            .await?
            .into_session(false);
        let mut first: Option<Labelled> = None;
        let mut labels = self.by_label.finish().await?;
        while let Some(labelled) = labels.next().await {
            let labelled = labelled?;
            if first
                .as_ref()
                .is_none_or(|first| first.label != labelled.label)
            {
                if labelled.tied {
                    labels.close().await?;
                    return Err(WriteError::AmbiguousLabel(labelled.label.into()));
                }
                first = Some(labelled.clone());
            }
            let at = first.as_ref().map_or(labelled.place, |first| first.place);
            let retained = labelled.retained() + std::mem::size_of::<(Place, Place)>();
            by_first
                .push_with_size((at, labelled.place), (at, labelled), retained)
                .await?;
        }

        let mut by_place: SortSession<Place, Numbered> = self
            .sorter
            .submit(estimate().labelled("owl-json-numbers"))
            .await?
            .into_session(false);
        let mut current = None;
        let mut number = 0;
        let mut firsts = by_first.finish().await?;
        while let Some(row) = firsts.next().await {
            let (at, Labelled { label, place, .. }) = row?;
            if current.is_some_and(|current| current != at) {
                number += 1;
            }
            current = Some(at);
            let numbered = Numbered {
                label,
                place,
                number,
            };
            let retained = numbered.retained();
            by_place.push_with_size(place, numbered, retained).await?;
        }
        Ok(LineNumbers {
            sorted: by_place.finish().await?,
            next: None,
        })
    }
}

impl LineNumbers {
    /// The numbers of the labels of `line`. Lines must be asked for in order.
    pub(super) async fn of(&mut self, line: u64) -> Result<HashMap<String, u64>, WriteError> {
        // bounded: the anonymous individuals of one axiom or header.
        let mut numbers = HashMap::new();
        loop {
            if self.next.is_none() {
                self.next = self.sorted.next().await.transpose()?;
            }
            match self.next.take() {
                Some(numbered) if numbered.place.line == line => {
                    numbers.insert(numbered.label, numbered.number);
                }
                next => {
                    self.next = next;
                    return Ok(numbers);
                }
            }
        }
    }
}
