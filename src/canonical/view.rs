//! How the individuals of a line see it.

use std::{cmp::Ordering, fmt::Write, iter::zip};

use super::{
    filling::{Filled, Run},
    hasher::ListHasher,
};

/// The views of one line.
pub(super) struct Views {
    /// The view of each label, by its number.
    // bounded: the anonymous individuals of one axiom or header.
    pub(super) views: Vec<String>,
    /// The work that it took, which is the same for every order and labelling.
    pub(super) work: usize,
}

/// The positions of one label among the tokens of a line, ascending.
#[derive(Clone, Default)]
struct Positions(Vec<usize>);

impl Filled {
    /// The view that each of the `labels` has of this line, in which those of
    /// interest look alike.
    ///
    /// The line is hashed once. A label adds only its positions, in the order
    /// of equal elements that gives it the least list.
    pub(super) fn views(&self, labels: usize) -> Views {
        // bounded: the places of the labels in one axiom or header.
        let mut positions = vec![Positions::default(); labels];
        for (position, &label) in self.labels.iter().enumerate() {
            positions[label].0.push(position);
        }
        let mut work = self.text.len() + self.labels.len();
        // The number of the last run that each label was moved in.
        let mut moved = vec![usize::MAX; labels];
        for (number, run) in self.runs.iter().enumerate() {
            let tokens = run.first..run.first + run.each * run.count;
            work += tokens.len();
            // Labels move only within the run, so these are the ones in it.
            for &label in &self.labels[tokens] {
                if std::mem::replace(&mut moved[label], number) != number {
                    positions[label].put_first(run);
                }
            }
        }
        let whole = ListHasher::text(&self.text).to_string();
        let views: Vec<String> = positions
            .iter()
            .map(|positions| {
                let mut view = whole.clone();
                for position in &positions.0 {
                    write!(view, " {position}").expect("a String accepts all text");
                }
                view
            })
            .collect();
        work += views.iter().map(String::len).sum::<usize>();
        Views { views, work }
    }
}

impl Positions {
    /// Order the equal elements of `run` so that the positions are least.
    fn put_first(&mut self, run: &Run) {
        let start = self.0.partition_point(|&position| position < run.first);
        let end = run.first + run.each * run.count;
        let end = self.0.partition_point(|&position| position < end);
        let inside = &mut self.0[start..end];
        if let [position] = inside {
            *position = run.first + (*position - run.first) % run.each;
            return;
        }
        let element = |position: usize| (position - run.first) / run.each;
        let mut elements: Vec<Vec<usize>> = inside
            .chunk_by(|&left, &right| element(left) == element(right))
            .map(|positions| {
                let within = |&position: &usize| (position - run.first) % run.each;
                positions.iter().map(within).collect()
            })
            .collect();
        elements.sort_unstable_by(|left, right| Self::compare(left, right));
        let positions = elements.iter().enumerate().flat_map(|(index, element)| {
            let start = run.first + index * run.each;
            element.iter().map(move |position| start + position)
        });
        for (place, position) in zip(inside, positions) {
            *place = position;
        }
    }

    /// The end of a list counts as greater than any position.
    fn compare(left: &[usize], right: &[usize]) -> Ordering {
        zip(left, right)
            .map(|(left, right)| left.cmp(right))
            .find(|order| order.is_ne())
            .unwrap_or_else(|| right.len().cmp(&left.len()))
    }
}
