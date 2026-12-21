//! Arguments that form a set in the structural specification.

use std::ops::Range;

use super::{
    Labels,
    renderer::{Rendered, Renderer},
};

/// One element of a set: its text, and its labels among all that are counted.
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
        if !self.is_canonical() || (items.len() == 1 && minimum <= 1) {
            return self.list(items, write);
        }
        let start = self.out.len();
        let first_label = self.labels.count();
        // bounded: the operands of one construct in memory.
        let mut elements: Vec<Element> = Vec::with_capacity(items.len());
        for item in items {
            let (text, label) = (self.out.len() - start, self.labels.count() - first_label);
            write(self, item)?;
            elements.push(Element {
                text: text..self.out.len() - start,
                labels: label..self.labels.count() - first_label,
            });
        }
        let text = self.out.split_off(start);
        elements.sort_by(|left, right| text[left.text.clone()].cmp(&text[right.text.clone()]));
        match &mut self.labels {
            Labels::Tokens { written, .. } => {
                let labels = written.split_off(first_label);
                for element in &elements {
                    written.extend_from_slice(&labels[element.labels.clone()]);
                }
            }
            labels => {
                elements
                    .dedup_by(|left, right| text[left.text.clone()] == text[right.text.clone()]);
                if let Labels::Collect(labels) = labels
                    && labels.found.len() > first_label
                {
                    labels.in_set = true;
                }
            }
        }
        let repeats = minimum.saturating_sub(elements.len());
        let least = elements.first().into_iter().cycle().take(repeats);
        for (index, element) in least.chain(&elements).enumerate() {
            if index > 0 {
                self.comma();
            }
            self.out.push_str(&text[element.text.clone()]);
        }
        Ok(())
    }
}
