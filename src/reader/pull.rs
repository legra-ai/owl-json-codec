//! The reader and its line form.

use std::collections::HashSet;

use iri_rfc3987::Iri;
use tokio::io::AsyncRead;

use super::{GraphHandling, ReadOptions, input::Input, pretty::PrettyState};
use crate::{
    AxiomEntry, AxiomGraph, DocumentForm, EncodingFault, ErrorKind, Extension, FlattenedGraphs,
    Header, HeaderFault, LimitKind, LineFault, Notice, PrettyFault, ReadError,
    json::{Fault, Framer, Framing, Parsed, TextEnd, WithinPath},
    parse::{AxiomPlace, Context, HeaderText, Parser},
};

/// The byte order mark, which a document must not have.
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// What comes next in the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum State {
    Header,
    Lines,
    Pretty(PrettyState),
    Done,
    Stopped,
}

/// An OWL/JSON reader that pulls one axiom at a time.
///
/// It reads from the source only when the caller asks for the next axiom and
/// the buffered bytes do not hold it. Its memory is bounded by
/// [`Limits::line_bytes`](crate::Limits::line_bytes), not by the document.
///
/// The first error stops the reader. Later calls return
/// [`ReadError::Stopped`]. Dropping a pending future loses nothing: the next
/// call continues where it was.
pub struct OwlJsonReader<R> {
    pub(super) input: Input<R>,
    scope: Iri<String>,
    options: ReadOptions,
    header: Option<Header>,
    pub(super) state: State,
    // bounded: limited by `Limits::graphs`.
    graphs: HashSet<Iri<String>>,
    default_graph: bool,
    // bounded: at most one notice, `N01`.
    notices: Vec<Notice>,
}

impl<R: AsyncRead + Unpin> OwlJsonReader<R> {
    /// Read `source`. The labels of its anonymous individuals are scoped to
    /// `scope`, which must differ between documents that are merged.
    #[must_use]
    pub fn new(source: R, scope: Iri<String>, options: ReadOptions) -> Self {
        Self {
            input: Input::new(source, options.memory()),
            scope,
            options,
            header: None,
            state: State::Header,
            graphs: HashSet::new(),
            default_graph: false,
            notices: Vec::new(),
        }
    }

    /// The header. The first call reads it.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the source fails or the header is invalid.
    pub async fn header(&mut self) -> Result<&Header, ReadError> {
        if self.state == State::Header {
            let result = self.read_header().await;
            self.stop_on_error(result)?;
        }
        self.header.as_ref().ok_or(ReadError::Stopped)
    }

    /// The next axiom in document order, or `None` at the end.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the source fails or the document is invalid.
    pub async fn next_axiom(&mut self) -> Result<Option<AxiomEntry>, ReadError> {
        self.header().await?;
        let result = match self.state {
            State::Done => return Ok(None),
            State::Header | State::Stopped => return Err(ReadError::Stopped),
            State::Lines => self.next_line().await,
            State::Pretty(state) => self.next_element(state).await,
        };
        let entry = self.stop_on_error(result)?;
        if entry.is_none() {
            self.finish();
        }
        Ok(entry)
    }

    /// The form of the document, once the header is read.
    #[must_use]
    pub fn form(&self) -> Option<DocumentForm> {
        self.header.as_ref()?;
        Some(if self.input.counts_lines() {
            DocumentForm::Lines
        } else {
            DocumentForm::Pretty
        })
    }

    /// The notices so far. They are complete once
    /// [`next_axiom`](Self::next_axiom) has returned `None`.
    #[must_use]
    pub fn notices(&self) -> &[Notice] {
        &self.notices
    }

    fn stop_on_error<T>(&mut self, result: Result<T, ReadError>) -> Result<T, ReadError> {
        if result.is_err() {
            self.state = State::Stopped;
        }
        result
    }

    fn finish(&mut self) {
        self.state = State::Done;
        let declared = self
            .header
            .as_ref()
            .is_some_and(|header| header.declares(Extension::Graph));
        if declared && self.options.graphs() == GraphHandling::Flatten {
            self.notices.push(Notice::GraphsFlattened(FlattenedGraphs {
                named: self.graphs.len(),
                default: self.default_graph,
            }));
        }
    }

    async fn read_header(&mut self) -> Result<(), ReadError> {
        self.input.require(BYTE_ORDER_MARK.len()).await?;
        if self.input.window().starts_with(BYTE_ORDER_MARK) {
            return Err(self.input.reject(EncodingFault::ByteOrderMark).into());
        }
        let (length, colon) = self.frame_header().await?;
        let (bytes, mut end) = self.input.piece(length, self.options.limits());
        if colon.is_some() && end == TextEnd::Complete {
            end = TextEnd::Axioms;
        }
        let text = HeaderText {
            bytes,
            end,
            scope: &self.scope,
            limits: self.options.limits(),
        };
        let (header, after) = text
            .read()
            .and_then(|(header, after)| {
                self.accept(&header, length, colon)
                    .map(|()| (header, after))
            })
            .map_err(|fault| self.input.locate(*fault))?;
        match colon {
            Some(colon) => {
                self.input.forget_lines();
                self.input.consume(colon + 1);
                self.state = State::Pretty(PrettyState::Open);
            }
            None => {
                self.end_header_line(after).await?;
                self.state = State::Lines;
            }
        }
        self.header = Some(header);
        Ok(())
    }

    /// Buffer the header: its length, and for the pretty form, whose header
    /// stops before the name `axioms`, the offset of the colon after it.
    async fn frame_header(&mut self) -> Result<(usize, Option<usize>), ReadError> {
        let limit = self.options.limits().line_bytes.get();
        let mut blank = 0;
        loop {
            let window = self.input.window();
            blank += window[blank..]
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t' | b'\n'))
                .count();
            match window.get(blank) {
                Some(b'{') => break,
                // Enough for the parser to name the problem.
                Some(_) => {
                    self.input.require(blank + 5).await?;
                    return Ok((self.input.window().len(), None));
                }
                None if blank > limit => {
                    return Err(self.input.too_long(self.options.limits()).into());
                }
                None => {
                    if !self.input.fill().await? {
                        return Err(self.input.reject(HeaderFault::EmptyDocument).into());
                    }
                }
            }
        }
        let mut framer = Framer::at(blank);
        loop {
            match framer.advance(self.input.window(), true) {
                Framing::Complete { end } => return Ok((end, None)),
                // Further on it counts as too long, as when the bytes
                // before it arrive alone.
                Framing::Axioms { name, colon } if colon <= limit => {
                    return Ok((name, Some(colon)));
                }
                Framing::Axioms { colon, .. } => return Ok((colon, None)),
                Framing::Incomplete => {
                    let length = self.input.window().len();
                    if length > limit || !self.input.fill().await? {
                        return Ok((length, None));
                    }
                }
            }
        }
    }

    /// Check a valid header against the options and the form.
    fn accept(&self, header: &Header, length: usize, axioms: Option<usize>) -> Parsed<()> {
        let window = self.input.window();
        if axioms.is_none() {
            let start = window.iter().position(|&byte| byte == b'{').unwrap_or(0);
            if self.options.form() == Some(DocumentForm::Pretty) {
                return Err(Fault::new(length - 1, PrettyFault::MissingAxioms));
            }
            if let Some(line_feed) = memchr::memchr(b'\n', &window[..length]) {
                return Err(Fault::new(
                    line_feed,
                    if line_feed < start {
                        LineFault::Empty
                    } else {
                        LineFault::HeaderSpansLines
                    },
                ));
            }
        } else if self.options.form() == Some(DocumentForm::Lines) {
            return Err(Fault::new(length, LineFault::HeaderWithAxioms));
        }
        if header.declares(Extension::Graph) && self.options.graphs() == GraphHandling::Reject {
            let start = window.iter().position(|&byte| byte == b'{').unwrap_or(0);
            return Err(Fault::new(start, ErrorKind::GraphsNotAccepted)).at_member("extensions");
        }
        Ok(())
    }

    /// Read what follows the header on line 1.
    async fn end_header_line(&mut self, after: usize) -> Result<(), ReadError> {
        self.input.consume(after);
        let (length, fed) = self.frame_line().await?;
        let (bytes, end) = self.input.piece(length, self.options.limits());
        Parser::new(bytes, end, self.context(&Header::default()))
            .end_of_line()
            .map_err(|fault| self.input.locate(*fault))?;
        self.end_line(length, fed)
    }

    /// Buffer one line: its length without the line feed, and whether there
    /// is a line feed. It stops early at the line length limit.
    async fn frame_line(&mut self) -> Result<(usize, bool), ReadError> {
        let limit = self.options.limits().line_bytes.get();
        let mut scanned = 0;
        loop {
            let window = self.input.window();
            if let Some(found) = memchr::memchr(b'\n', &window[scanned..]) {
                return Ok((scanned + found, true));
            }
            scanned = window.len();
            if scanned > limit || !self.input.fill().await? {
                return Ok((scanned, false));
            }
        }
    }

    /// Consume a valid line, which must have had a line feed.
    fn end_line(&mut self, length: usize, fed: bool) -> Result<(), ReadError> {
        if !fed {
            let fault = Fault::new(length, EncodingFault::MissingFinalLineFeed);
            return Err(self.input.locate(*fault).into());
        }
        self.input.consume_line(length);
        Ok(())
    }

    async fn next_line(&mut self) -> Result<Option<AxiomEntry>, ReadError> {
        let (length, fed) = self.frame_line().await?;
        if length == 0 && !fed {
            return Ok(None);
        }
        let (bytes, end) = self.input.piece(length, self.options.limits());
        let entry = self
            .parse_line(bytes, end)
            .map_err(|fault| self.input.locate(*fault))?;
        self.end_line(length, fed)?;
        self.settle_graph(entry).map(Some)
    }

    fn parse_line(&self, bytes: &[u8], end: TextEnd) -> Parsed<AxiomEntry> {
        let header = self.header.as_ref().expect("the header comes first");
        let mut parser = Parser::new(bytes, end, self.context(header));
        if parser.cursor().peek_or_end()?.is_none() {
            return Err(Fault::new(0, LineFault::Empty));
        }
        let entry = parser.axiom_entry(AxiomPlace::Line)?;
        parser.end_of_line()?;
        Ok(entry)
    }

    pub(super) fn context<'c>(&'c self, header: &'c Header) -> Context<'c> {
        Context {
            prefixes: header.prefixes(),
            scope: &self.scope,
            limits: self.options.limits(),
            graphs: header.declares(Extension::Graph),
        }
    }

    pub(super) fn options(&self) -> &ReadOptions {
        &self.options
    }

    pub(super) fn known_header(&self) -> &Header {
        self.header.as_ref().expect("the header comes first")
    }

    /// Keep or count the axiom's graph, as the options say.
    pub(super) fn settle_graph(&mut self, mut entry: AxiomEntry) -> Result<AxiomEntry, ReadError> {
        if self.options.graphs() != GraphHandling::Flatten {
            return Ok(entry);
        }
        match entry.take_graph() {
            AxiomGraph::Default => self.default_graph = true,
            AxiomGraph::Named(graph) => {
                let limit = self.options.limits().graphs;
                if self.graphs.len() >= limit && !self.graphs.contains(&graph) {
                    return Err(self.input.reject(LimitKind::Graphs { limit }).into());
                }
                self.graphs.insert(graph);
            }
        }
        Ok(entry)
    }
}
