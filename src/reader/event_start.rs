//! The places of the last event and of an error. The bytes of the document
//! are counted once.

use rdf_structural_model::DocumentPosition;

/// Where the last event starts.
#[derive(Clone, Copy)]
enum Start {
    /// At this index of the input buffer.
    Buffered(usize),
    /// Its bytes have left the buffer.
    Passed(DocumentPosition),
}

/// Counts the lines and bytes that leave the input buffer. So it finds the last
/// event, also when its bytes have left, and an error in the buffer.
pub(super) struct EventStart {
    start: Option<Start>,
    /// An index of the input buffer and its place, up to which the bytes are
    /// counted.
    counted: (usize, DocumentPosition),
}

impl EventStart {
    pub(super) const fn new() -> Self {
        Self {
            start: None,
            counted: (0, DocumentPosition::START),
        }
    }

    /// The last event starts at `index` of the input buffer.
    pub(super) const fn mark(&mut self, index: usize) {
        self.start = Some(Start::Buffered(index));
    }

    /// Where the last event starts, given the input buffer. Events follow the
    /// order of the document, so its bytes are counted once for all calls.
    pub(super) fn position(&mut self, buffer: &[u8]) -> Option<DocumentPosition> {
        Some(match self.start? {
            Start::Buffered(index) => self.count(buffer, index),
            Start::Passed(position) => position,
        })
    }

    /// The first `length` bytes of the input buffer are about to be dropped.
    /// The last event starts in them if it starts in the buffer.
    pub(super) fn pass(&mut self, buffer: &[u8], length: usize) {
        self.start = self.position(buffer).map(Start::Passed);
        let front = self.count(buffer, length);
        self.counted = (0, front);
    }

    /// The place of `index` of the input buffer, which is not before the last
    /// event. Only an error asks for it, so nothing is kept.
    pub(super) fn place(&self, buffer: &[u8], index: usize) -> DocumentPosition {
        let (from, position) = self.counted;
        position.after(&buffer[from..index])
    }

    fn count(&mut self, buffer: &[u8], index: usize) -> DocumentPosition {
        let position = self.place(buffer, index);
        self.counted = (index, position);
        position
    }
}
