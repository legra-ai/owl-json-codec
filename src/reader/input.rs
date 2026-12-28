//! A sliding window over the source.

use std::{io, num::NonZeroU64};

use rdf_structural_model::DocumentPosition;
use tokio::io::{AsyncRead, AsyncReadExt};

use super::{event_start::EventStart, plan::MemoryPlan};
use crate::{
    EncodingFault, JsonFault, JsonPath, LimitKind, Limits, Position,
    error::{DocumentError, ErrorKind},
    json::{Fault, TextEnd},
};

/// U+FEFF in UTF-8.
const BYTE_ORDER_MARK: &[u8] = "\u{FEFF}".as_bytes();

/// The bytes read but not yet consumed, and where they are in the document.
pub(super) struct Input<R> {
    source: R,
    // bounded: one line or axiom, limited by `Limits::line_bytes`, and one read
    // within the memory budget.
    buffer: Vec<u8>,
    /// The size of the buffer, unless a line or axiom needs more.
    size: usize,
    /// The size up to which reads that fill the buffer double it.
    max_size: usize,
    start: usize,
    ended: bool,
    offset: u64,
    /// The current line, until the document is known to be pretty.
    line: Option<NonZeroU64>,
    /// Where the last event starts, also in a pretty document.
    event: EventStart,
}

impl<R: AsyncRead + Unpin> Input<R> {
    /// Read `source` as `memory` plans it.
    pub(super) fn new(source: R, memory: MemoryPlan) -> Self {
        Self {
            source,
            buffer: Vec::new(),
            size: memory.first_input(),
            max_size: memory.max_input(),
            start: 0,
            ended: false,
            offset: 0,
            line: Some(NonZeroU64::MIN),
            event: EventStart::new(),
        }
    }

    /// The bytes not yet consumed.
    pub(super) fn window(&self) -> &[u8] {
        &self.buffer[self.start..]
    }

    /// Wait for more bytes. `false` at the end of the source.
    pub(super) async fn fill(&mut self) -> io::Result<bool> {
        if self.ended {
            return Ok(false);
        }
        if self.start > 0 {
            self.event.pass(&self.buffer, self.start);
            self.buffer.drain(..self.start);
            self.start = 0;
        }
        self.make_room();
        let room = self.buffer.capacity() - self.buffer.len();
        loop {
            match self.source.read_buf(&mut self.buffer).await {
                Ok(0) => {
                    self.ended = true;
                    return Ok(false);
                }
                Ok(count) => {
                    if count == room {
                        // The source may have had more to give.
                        self.size = (2 * self.size).min(self.max_size);
                    }
                    return Ok(true);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }

    /// Have room for a read of at least half the buffer's size.
    fn make_room(&mut self) {
        let length = self.buffer.len();
        if length <= self.size / 2 {
            if self.buffer.capacity() < self.size {
                self.buffer.reserve_exact(self.size - length);
            }
        } else if self.buffer.capacity() - length < self.size / 2 {
            // A line or axiom longer than half the buffer.
            self.buffer.reserve(self.size);
        }
    }

    /// Drop the first `length` bytes of the window.
    pub(super) fn consume(&mut self, length: usize) {
        self.start += length;
        self.offset += length as u64;
    }

    /// An event starts at the first `{` of the window. The caller consumes it
    /// before anything else.
    pub(super) fn mark_event(&mut self) {
        let brace = memchr::memchr(b'{', self.window()).unwrap_or(0);
        self.event.mark(self.start + brace);
    }

    /// Where the last event starts.
    pub(super) fn event_position(&mut self) -> Option<DocumentPosition> {
        self.event.position(&self.buffer)
    }

    /// Drop a line of `length` bytes and its line feed.
    pub(super) fn consume_line(&mut self, length: usize) {
        self.consume(length + 1);
        self.line = self.line.and_then(|line| line.checked_add(1));
    }

    /// Lines have no meaning from here on.
    pub(super) fn forget_lines(&mut self) {
        self.line = None;
    }

    /// Whether lines still have a meaning.
    pub(super) fn counts_lines(&self) -> bool {
        self.line.is_some()
    }

    /// The document position of a byte in the window.
    fn position(&self, at: usize) -> Position {
        let offset = self.offset + at as u64;
        match self.line {
            None => Position::at_offset(offset),
            Some(line) => {
                let window = self.window();
                let before = &window[..at.min(window.len())];
                let passed = memchr::memchr_iter(b'\n', before).count() as u64;
                Position::in_line(line.saturating_add(passed), offset)
            }
        }
    }

    /// Give a fault in the window its place in the document.
    pub(super) fn locate(&self, fault: Fault) -> DocumentError {
        DocumentError::new(
            fault.kind,
            self.position(fault.offset),
            JsonPath::from_inner_first(fault.path),
        )
    }

    /// Wait until the window has at least `length` bytes or the source ends.
    pub(super) async fn require(&mut self, length: usize) -> io::Result<()> {
        while self.window().len() < length && self.fill().await? {}
        Ok(())
    }

    /// Skip a byte order mark at the very start of the source.
    pub(super) async fn skip_byte_order_mark(&mut self) -> io::Result<()> {
        // After a dropped call the first mark may be consumed already.
        if self.offset == 0 {
            self.require(BYTE_ORDER_MARK.len()).await?;
            if self.window().starts_with(BYTE_ORDER_MARK) {
                self.consume(BYTE_ORDER_MARK.len());
            }
        }
        Ok(())
    }

    /// Skip whitespace and return the next byte, without consuming it.
    /// `None` at the end of the source.
    pub(super) async fn next_token(&mut self) -> io::Result<Result<Option<u8>, Fault>> {
        loop {
            let window = self.window();
            let blank = window
                .iter()
                .position(|byte| !matches!(byte, b' ' | b'\t' | b'\n'))
                .unwrap_or(window.len());
            let next = window.get(blank).copied();
            match next {
                Some(b'\r') => {
                    return Ok(Err(*Fault::new(blank, EncodingFault::CarriageReturn)));
                }
                Some(byte) => {
                    self.consume(blank);
                    if byte == BYTE_ORDER_MARK[0] {
                        self.require(BYTE_ORDER_MARK.len()).await?;
                        if self.window().starts_with(BYTE_ORDER_MARK) {
                            return Ok(Err(*Fault::new(0, EncodingFault::ByteOrderMark)));
                        }
                    }
                    return Ok(Ok(Some(byte)));
                }
                None => {
                    self.consume(blank);
                    if !self.fill().await? {
                        return Ok(Ok(None));
                    }
                }
            }
        }
    }

    /// The error for a source that ends too early.
    pub(super) fn unexpected_end(&self) -> DocumentError {
        self.locate(*Fault::new(self.window().len(), JsonFault::UnexpectedEnd))
    }

    /// The error for the byte at the start of the window.
    pub(super) fn reject(&self, kind: impl Into<ErrorKind>) -> DocumentError {
        self.locate(*Fault::new(0, kind))
    }

    /// The error for a line or axiom that is longer than `limits` allow.
    pub(super) fn too_long(&self, limits: &Limits) -> DocumentError {
        let limit = limits.line_bytes.get();
        self.locate(*Fault::new(limit, LimitKind::LineBytes { limit }))
    }

    /// The first `length` bytes, cut at the line length limit.
    pub(super) fn piece(&self, length: usize, limits: &Limits) -> (&[u8], TextEnd) {
        let limit = limits.line_bytes.get();
        if length > limit {
            (&self.window()[..limit], TextEnd::Limit)
        } else {
            (&self.window()[..length], TextEnd::Complete)
        }
    }
}
