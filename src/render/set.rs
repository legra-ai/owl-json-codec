//! Arguments that form a set in the structural specification.

use std::ops::Range;

use super::{
    labels::Mark,
    renderer::{Rendered, Renderer},
};

/// One element of a set: its text, and what was collected in it.
struct Element {
    text: Range<usize>,
    collected: Range<Mark>,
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
        let first = self.collected.mark();
        // bounded: the operands of one construct in memory.
        let mut elements: Vec<Element> = Vec::with_capacity(items.len());
        for item in items {
            let (text, mark) = (self.out.len(), self.collected.mark());
            write(self, item)?;
            elements.push(Element {
                text: text - start..self.out.len() - start,
                collected: mark.since(first)..self.collected.mark().since(first),
            });
        }
        let text = self.out.split_off(start);
        elements.sort_by(|left, right| text[left.text.clone()].cmp(&text[right.text.clone()]));
        elements.dedup_by(|left, right| text[left.text.clone()] == text[right.text.clone()]);
        let collected = self.collected.split_off(first);
        let repeats = minimum.saturating_sub(elements.len());
        let least = elements.first().into_iter().cycle().take(repeats);
        // bounded: the operands of one construct in memory.
        let mut places = Vec::new();
        for (index, element) in least.chain(&elements).enumerate() {
            if index > 0 {
                self.comma();
            }
            let at = self.out.len();
            self.out.push_str(&text[element.text.clone()]);
            if !collected.found.is_empty() {
                let from = start + element.text.start;
                self.collected
                    .extend(&collected, &element.collected, from, at);
                places.push(at..self.out.len());
            }
        }
        if !places.is_empty() {
            self.collected.sets.push(places);
        }
        Ok(())
    }
}
