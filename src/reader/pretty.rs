//! The `axioms` array and the end of a pretty document.

use tokio::io::AsyncRead;

use super::pull::{OwlJsonReader, State};
use crate::{
    AxiomEntry, JsonFault, PrettyFault, ReadError,
    error::DocumentError,
    json::{Fault, Framer, Framing, Parsed, TextEnd, WithinPath},
    parse::{AxiomPlace, Parser, Placed},
};

/// The name of the member that holds the axioms.
const AXIOMS: &str = "axioms";

/// The place in a pretty document after its header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrettyState {
    /// After the colon of `axioms`.
    Open,
    /// Before element `index`, or the comma in front of it.
    Element { index: usize },
    /// After the comma in front of element `index`.
    AfterComma { index: usize },
    /// After the closing bracket of the array.
    Close,
    /// After the closing brace of the document.
    End,
}

impl<R: AsyncRead + Unpin> OwlJsonReader<R> {
    /// The next element of the `axioms` array. The state advances with every
    /// consumed token, so a dropped future can be resumed.
    pub(super) async fn next_element(
        &mut self,
        mut state: PrettyState,
    ) -> Result<Option<AxiomEntry>, ReadError> {
        loop {
            let token = match self.input.next_token().await? {
                Ok(Some(token)) => token,
                Ok(None) if state == PrettyState::End => return Ok(None),
                Ok(None) => return Err(self.input.unexpected_end().into()),
                Err(fault) => return Err(self.input.locate(fault).into()),
            };
            state = match (state, token) {
                (PrettyState::Open, b'[') => PrettyState::Element { index: 0 },
                (PrettyState::Open, _) => return Err(self.reject_axioms_value().await?.into()),
                (PrettyState::Element { .. }, b']') => PrettyState::Close,
                (PrettyState::Element { index }, b',') if index > 0 => {
                    PrettyState::AfterComma { index }
                }
                (PrettyState::Element { index: 0 }, _) => return self.element(0).await,
                (PrettyState::AfterComma { index }, _) => return self.element(index).await,
                (PrettyState::Close, b'}') => PrettyState::End,
                (PrettyState::Close, b',') => {
                    return Err(self.input.reject(PrettyFault::AxiomsNotLast).into());
                }
                (PrettyState::End, _) => {
                    return Err(self.input.reject(PrettyFault::TrailingContent).into());
                }
                _ => return Err(self.input.reject(JsonFault::UnexpectedCharacter).into()),
            };
            self.input.consume(1);
            self.state = State::Pretty(state);
        }
    }

    /// The error of an `axioms` member that is not an array.
    async fn reject_axioms_value(&mut self) -> Result<DocumentError, ReadError> {
        self.input.require(5).await?;
        let (bytes, end) = self.partial();
        let context = self.context(self.known_header());
        let fault = Parser::new(bytes, end, context)
            .cursor()
            .enter_array()
            .at_member(AXIOMS);
        Ok(match fault {
            Err(fault) => self.input.locate(*fault),
            Ok(()) => self.input.reject(JsonFault::UnexpectedCharacter),
        })
    }

    /// The whole window, cut at the line length limit.
    fn partial(&self) -> (&[u8], TextEnd) {
        let length = self.input.window().len();
        self.input.piece(length, self.options().limits())
    }

    /// Read the element at the start of the window.
    async fn element(&mut self, index: usize) -> Result<Option<AxiomEntry>, ReadError> {
        let length = self.frame_element().await?;
        let (bytes, end) = self.input.piece(length, self.options().limits());
        let entry = self
            .parse_element(bytes, end)
            .and_then(|placed| self.settle_graph(placed))
            .at_index(index)
            .at_member(AXIOMS)
            .map_err(|fault| self.input.locate(*fault))?;
        self.input.mark_event();
        self.input.consume(length);
        self.state = State::Pretty(PrettyState::Element { index: index + 1 });
        Ok(Some(entry))
    }

    fn parse_element(&self, bytes: &[u8], end: TextEnd) -> Parsed<Placed> {
        let context = self.context(self.known_header());
        let mut parser = Parser::new(bytes, end, context);
        let placed = parser.axiom_entry(AxiomPlace::Element)?;
        match parser.cursor().peek_or_end()? {
            None => Ok(placed),
            Some(_) => Err(Fault::new(
                parser.cursor().position(),
                JsonFault::UnexpectedCharacter,
            )),
        }
    }

    /// Buffer one array element and return its length.
    async fn frame_element(&mut self) -> Result<usize, ReadError> {
        self.input.require(5).await?;
        if !self.input.window().starts_with(b"{") {
            // Not an axiom. These bytes are enough to say what it is.
            return Ok(self.input.window().len());
        }
        let limit = self.options().limits().line_bytes.get();
        let mut framer = Framer::default();
        loop {
            match framer.advance(self.input.window(), false) {
                Framing::Complete { end } => return Ok(end),
                Framing::Axioms { .. } => unreachable!("only a header is searched for axioms"),
                Framing::Incomplete => {
                    let length = self.input.window().len();
                    if length > limit || !self.input.fill().await? {
                        return Ok(length);
                    }
                }
            }
        }
    }
}
