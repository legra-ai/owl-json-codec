//! Buffered text on its way to an asynchronous destination.

use std::io;

use tokio::io::{AsyncWrite, AsyncWriteExt};

/// Text is passed on once this much has collected.
const FULL: usize = 64 * 1024;

/// A destination and the text it has not taken yet.
///
/// Text is appended without waiting, and only when the buffer has room.
/// Waiting happens between texts, so a dropped future never leaves half a
/// text behind: the next call continues with the rest.
pub(crate) struct Output<W> {
    sink: W,
    // bounded: `FULL` bytes and one appended text.
    buffer: String,
    written: usize,
}

impl<W: AsyncWrite + Unpin> Output<W> {
    pub(crate) fn new(sink: W) -> Self {
        Self {
            sink,
            buffer: String::new(),
            written: 0,
        }
    }

    /// Wait until the buffer has room for one more text.
    pub(crate) async fn ready(&mut self) -> io::Result<()> {
        if self.buffer.len() >= FULL {
            self.drain().await?;
        }
        Ok(())
    }

    /// The buffer, to append one text to after [`Self::ready`].
    pub(crate) fn text(&mut self) -> &mut String {
        &mut self.buffer
    }

    /// Wait until the destination has taken and flushed everything.
    pub(crate) async fn flush(&mut self) -> io::Result<()> {
        self.drain().await?;
        self.sink.flush().await
    }

    pub(crate) fn into_sink(self) -> W {
        self.sink
    }

    async fn drain(&mut self) -> io::Result<()> {
        while self.written < self.buffer.len() {
            match self
                .sink
                .write(&self.buffer.as_bytes()[self.written..])
                .await
            {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(taken) => self.written += taken,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        self.buffer.clear();
        self.written = 0;
        Ok(())
    }
}
