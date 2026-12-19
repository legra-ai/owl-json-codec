//! Arguments that form a set in the structural specification.

use std::ops::Range;

use super::{
    Labels, Occurrence,
    renderer::{Rendered, Renderer},
};

/// One rendered element: its text and its masked labels.
struct Element {
    text: Range<usize>,
    labels: Range<usize>,
}

impl Renderer<'_> {
    /// Write `items` separated by commas. The canonical form sorts them by
    /// their text, drops duplicates, and repeats the least element until
    /// there are `minimum`.
    pub(super) fn set<T>(
        &mut self,
        items: &[T],
        minimum: usize,
        mut write: impl FnMut(&mut Self, &T) -> Rendered,
    ) -> Rendered {
        if !self.is_canonical() {
            return self.list(items, write);
        }
        let text_start = self.out.len();
        let labels_start = self.labels.masked();
        // bounded: the operands of one construct in memory.
        let mut elements = Vec::with_capacity(items.len());
        for item in items {
            let (text, labels) = (self.out.len(), self.labels.masked());
            write(self, item)?;
            elements.push(Element {
                text: text - text_start..self.out.len() - text_start,
                labels: labels - labels_start..self.labels.masked() - labels_start,
            });
        }
        let text = self.out.split_off(text_start);
        let mut occurrences = match &mut self.labels {
            Labels::Mask(occurrences) => occurrences.split_off(labels_start),
            Labels::Keep | Labels::Number(_) => Vec::new(),
        };
        Self::order(&mut elements, &text, &mut occurrences);
        let repeats = minimum.saturating_sub(elements.len());
        let least = elements.first().into_iter().cycle().take(repeats);
        for (index, element) in least.chain(&elements).enumerate() {
            if index > 0 {
                self.comma();
            }
            self.out.push_str(&text[element.text.clone()]);
            if let Labels::Mask(kept) = &mut self.labels {
                kept.extend_from_slice(&occurrences[element.labels.clone()]);
            }
        }
        Ok(())
    }

    /// Sort and deduplicate by text, then by label. Elements that differ only
    /// in their labels are marked as tied.
    fn order(elements: &mut Vec<Element>, text: &str, occurrences: &mut [Occurrence]) {
        let labels = |element: &Element| {
            occurrences[element.labels.clone()]
                .iter()
                .map(|occurrence| occurrence.label.as_str())
        };
        elements.sort_by(|left, right| {
            text[left.text.clone()]
                .cmp(&text[right.text.clone()])
                .then_with(|| labels(left).cmp(labels(right)))
        });
        elements.dedup_by(|left, right| {
            text[left.text.clone()] == text[right.text.clone()] && labels(left).eq(labels(right))
        });
        if occurrences.is_empty() {
            return;
        }
        for pair in elements.windows(2) {
            if text[pair[0].text.clone()] == text[pair[1].text.clone()] {
                for element in pair {
                    for occurrence in &mut occurrences[element.labels.clone()] {
                        occurrence.tied = true;
                    }
                }
            }
        }
    }
}
