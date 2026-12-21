//! Replacing the labels of a line by tokens.

use std::{fmt::Write, ops::Range};

use super::{template::Template, token::Token};

/// The substituted text of a line.
pub(super) struct Filled {
    pub(super) text: String,
    /// The label at every token, in the order of the text.
    // bounded: the places of the labels in one axiom or header.
    pub(super) labels: Vec<usize>,
    /// The runs of equal elements with tokens, inner ones first.
    // bounded: the operands of one axiom or header.
    pub(super) runs: Vec<Run>,
}

/// Equal elements that follow each other in a set.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    /// The index of the first token.
    pub(super) first: usize,
    /// The number of tokens in each element.
    pub(super) each: usize,
    /// The number of elements.
    pub(super) count: usize,
}

/// One element of a set in the text that is being written.
struct Element {
    text: Range<usize>,
    labels: Range<usize>,
    runs: Range<usize>,
}

/// Copies a template from left to right.
struct Filling<'t> {
    template: &'t Template,
    tokens: &'t [Token],
    /// The offset in the template up to which all is copied.
    copied: usize,
    next_spot: usize,
    next_set: usize,
    filled: Filled,
}

impl Template {
    /// The text with a token for each label. The sets are sorted again.
    pub(super) fn fill(&self, tokens: &[Token]) -> Filled {
        let mut filling = Filling {
            template: self,
            tokens,
            copied: 0,
            next_spot: 0,
            next_set: 0,
            filled: Filled {
                text: String::with_capacity(self.text.len() + 4 * self.spots.len()),
                labels: Vec::with_capacity(self.spots.len()),
                runs: Vec::new(),
            },
        };
        filling.copy_until(self.text.len());
        filling.filled
    }
}

impl Filling<'_> {
    /// Copy the template up to `end`. Sets inside sets go one level deeper
    /// into the call stack, as they did when the line was written first.
    fn copy_until(&mut self, end: usize) {
        loop {
            let spot = self.template.spots.get(self.next_spot);
            let spot = spot.filter(|spot| spot.at < end);
            let set = self.template.sets.get(self.next_set);
            let set = set.and_then(|elements| elements.first());
            let set = set.filter(|first| first.start < spot.map_or(end, |spot| spot.at));
            if let Some(first) = set {
                self.copy_plain(first.start);
                self.set();
            } else if let Some(spot) = spot {
                self.copy_plain(spot.at);
                write!(self.filled.text, "{}", self.tokens[spot.label])
                    .expect("a String accepts all text");
                self.filled.labels.push(spot.label);
                self.next_spot += 1;
            } else {
                return self.copy_plain(end);
            }
        }
    }

    fn copy_plain(&mut self, end: usize) {
        self.filled
            .text
            .push_str(&self.template.text[self.copied..end]);
        self.copied = end;
    }

    /// Copy the elements of the next set, and sort them.
    fn set(&mut self) {
        let template = self.template;
        let set = &template.sets[self.next_set];
        self.next_set += 1;
        let start = self.filled.text.len();
        let first_label = self.filled.labels.len();
        let first_run = self.filled.runs.len();
        let mut elements = Vec::with_capacity(set.len());
        for element in set {
            let text = self.filled.text.len() - start;
            let label = self.filled.labels.len() - first_label;
            let run = self.filled.runs.len() - first_run;
            // Not the comma before it.
            self.copied = element.start;
            self.copy_until(element.end);
            elements.push(Element {
                text: text..self.filled.text.len() - start,
                labels: label..self.filled.labels.len() - first_label,
                runs: run..self.filled.runs.len() - first_run,
            });
        }
        let text = self.filled.text.split_off(start);
        let labels = self.filled.labels.split_off(first_label);
        let runs = self.filled.runs.split_off(first_run);
        elements.sort_by(|left, right| text[left.text.clone()].cmp(&text[right.text.clone()]));
        let mut equal: Option<Run> = None;
        let mut found = Vec::new();
        for (index, element) in elements.iter().enumerate() {
            if index > 0 {
                self.filled.text.push(',');
            }
            self.filled.text.push_str(&text[element.text.clone()]);
            let first = self.filled.labels.len();
            self.filled
                .labels
                .extend_from_slice(&labels[element.labels.clone()]);
            let inner = runs[element.runs.clone()].iter();
            self.filled.runs.extend(inner.map(|run| Run {
                first: run.first - first_label - element.labels.start + first,
                ..*run
            }));
            let before = index.checked_sub(1).map(|index| &elements[index]);
            let is_equal = before
                .is_some_and(|before| text[before.text.clone()] == text[element.text.clone()]);
            match &mut equal {
                Some(run) if is_equal => run.count += 1,
                _ => found.extend(equal.replace(Run {
                    first,
                    each: element.labels.len(),
                    count: 1,
                })),
            }
        }
        found.extend(equal);
        found.retain(|run| run.count > 1 && run.each > 0);
        self.filled.runs.append(&mut found);
    }
}
