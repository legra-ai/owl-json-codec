//! The writer.

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use owl_structural_model::Axiom;
use tokio::io::AsyncWrite;

use super::Output;
use crate::{
    AxiomEntry, AxiomGraph, DocumentForm, Extension, Header, Prefixes, WriteError,
    render::{Codes, Layout, Renderer},
};

/// What the writer has written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Progress {
    Nothing,
    Header,
    Axioms,
    Stopped,
}

/// An OWL/JSON writer that takes one axiom at a time.
///
/// Every value keeps its order, labels and import locations. IRIs are
/// shortened with the header's prefixes. A filler or datatype that is the
/// default is left out.
///
/// Call [`finish`](Self::finish) at the end: it writes what is still buffered
/// and closes a pretty document. A value that cannot be written is rejected
/// as a whole, and the writer continues. When the destination fails, the
/// writer stops. Dropping a pending future leaves the value unwritten and the
/// output intact.
pub struct OwlJsonWriter<W> {
    output: Output<W>,
    form: DocumentForm,
    progress: Progress,
    prefixes: Prefixes,
    graphs: bool,
    /// The characters that a line of the pretty form aims at.
    width: NonZeroUsize,
    full_addresses: bool,
    codes: Option<Codes>,
    /// Whether an empty line comes before the next axiom.
    empty_line: bool,
    /// The one scope of the document's anonymous individuals.
    scope: Option<Iri<String>>,
    /// The compact text of one value, before it is laid out.
    // bounded: one axiom or header.
    compact: String,
}

impl<W: AsyncWrite + Unpin> OwlJsonWriter<W> {
    /// The width of a line of the pretty form, unless
    /// [`with_line_width`](Self::with_line_width) gives another.
    const LINE_WIDTH: NonZeroUsize = NonZeroUsize::new(88).unwrap();

    /// Write a document of `form` to `sink`.
    #[must_use]
    pub fn new(sink: W, form: DocumentForm) -> Self {
        Self {
            output: Output::new(sink),
            form,
            progress: Progress::Nothing,
            prefixes: Prefixes::default(),
            graphs: false,
            width: Self::LINE_WIDTH,
            full_addresses: false,
            codes: None,
            empty_line: false,
            scope: None,
            compact: String::new(),
        }
    }

    /// In the pretty form, put an array or object on one line if that has at
    /// most `characters`, and otherwise each of its parts on a line of its
    /// own. The default is 88.
    ///
    /// Characters are counted as they are written, with the indentation: `é`
    /// is one, and the code `\u200B` is six. A line can be longer: a string is
    /// never divided, and the comma and the brackets that close what is around
    /// an array do not count.
    #[must_use]
    pub fn with_line_width(mut self, characters: NonZeroUsize) -> Self {
        self.width = characters;
        self
    }

    /// Write the addresses of the ontology, its version and its imports in
    /// full, as in `"<http://example.org/shop>"`, also if a prefix fits. They
    /// name documents and no entity of the ontology. Off by default.
    #[must_use]
    pub fn with_full_addresses(mut self) -> Self {
        self.full_addresses = true;
        self
    }

    /// Write a code such as `\u200B` for each character that `chosen` says
    /// yes to, in every string: texts, IRIs, names and prefixes. A reader gets
    /// the same values. Off by default.
    ///
    /// The usual choice is `InvisibleCharacters::contains` of
    /// [rdf-canonical-form](https://crates.io/crates/rdf-canonical-form), for
    /// the characters that nobody sees. Please use that rather than a list of
    /// your own.
    ///
    /// `chosen` is not asked about printable ASCII, from the space to `~`,
    /// which never gets a code. What JSON requires to be escaped is escaped
    /// whatever it says. A character above U+FFFF becomes two codes, as JSON
    /// requires.
    #[must_use]
    pub fn with_codes_for(mut self, chosen: fn(char) -> bool) -> Self {
        self.codes = Some(Codes::new(chosen));
        self
    }

    /// Put one empty line between the last axiom and the next one, to show
    /// where a group starts.
    ///
    /// It does nothing before the first axiom, after the last one, and in the
    /// line form, where an empty line is an error.
    pub const fn write_empty_line(&mut self) {
        self.empty_line = true;
    }

    /// Write the header, once and before any axiom.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] when the header is already written, has no
    /// OWL/JSON form, or the destination failed before.
    pub async fn write_header(&mut self, header: &Header) -> Result<(), WriteError> {
        match self.progress {
            Progress::Nothing => {}
            Progress::Stopped => return Err(WriteError::Stopped),
            Progress::Header | Progress::Axioms => return Err(WriteError::Order),
        }
        let mut scope = self.scope.clone();
        self.compact.clear();
        let prefixes = header.prefixes().as_map();
        Renderer::plain(&mut self.compact, prefixes, &mut scope)
            .with_full_addresses(self.full_addresses)
            .header(header)?;
        if let Some(codes) = self.codes {
            codes.put(&mut self.compact, 0);
        }
        let text = self.output.text();
        match self.form {
            DocumentForm::Lines => {
                text.push_str(&self.compact);
                text.push('\n');
            }
            DocumentForm::Pretty => {
                text.push_str("{\n  ");
                Layout::append_members(text, &self.compact, self.width.get(), 1);
                text.push_str(",\n  \"axioms\": [");
            }
        }
        self.scope = scope;
        self.prefixes = header.prefixes().clone();
        self.graphs = header.declares(Extension::Graph);
        self.progress = Progress::Header;
        Ok(())
    }

    /// Write an axiom of the default graph.
    ///
    /// # Errors
    ///
    /// As [`write_entry`](Self::write_entry).
    pub async fn write_axiom(&mut self, axiom: &Axiom) -> Result<(), WriteError> {
        self.write(axiom, &AxiomGraph::Default).await
    }

    /// Write an axiom with its graph.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] before the header, for a value that has no
    /// OWL/JSON form, and when the destination fails.
    pub async fn write_entry(&mut self, entry: &AxiomEntry) -> Result<(), WriteError> {
        self.write(entry.axiom(), entry.graph()).await
    }

    async fn write(&mut self, axiom: &Axiom, graph: &AxiomGraph) -> Result<(), WriteError> {
        match self.progress {
            Progress::Nothing => return Err(WriteError::Order),
            Progress::Stopped => return Err(WriteError::Stopped),
            Progress::Header | Progress::Axioms => {}
        }
        if !self.graphs && *graph != AxiomGraph::Default {
            return Err(WriteError::UndeclaredGraph);
        }
        let ready = self.output.ready().await;
        self.stop_on_error(ready)?;
        match self.form {
            DocumentForm::Lines => {
                let text = self.output.text();
                let start = text.len();
                let rendered = Renderer::plain(text, self.prefixes.as_map(), &mut self.scope)
                    .axiom(axiom, graph);
                if rendered.is_err() {
                    self.output.text().truncate(start);
                    return rendered;
                }
                let text = self.output.text();
                if let Some(codes) = self.codes {
                    codes.put(text, start);
                }
                text.push('\n');
            }
            DocumentForm::Pretty => {
                self.compact.clear();
                Renderer::plain(&mut self.compact, self.prefixes.as_map(), &mut self.scope)
                    .axiom(axiom, graph)?;
                if let Some(codes) = self.codes {
                    codes.put(&mut self.compact, 0);
                }
                let text = self.output.text();
                if self.progress == Progress::Axioms {
                    text.push(',');
                    if self.empty_line {
                        text.push('\n');
                    }
                }
                text.push_str("\n    ");
                Layout::append(text, &self.compact, self.width.get(), 2, 4);
            }
        }
        self.progress = Progress::Axioms;
        self.empty_line = false;
        Ok(())
    }

    /// End the document, pass everything on to the destination, flush it and
    /// return it.
    ///
    /// Dropping the pending future gives up the writer. The destination may
    /// then hold only the start of the document.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] when no header was written or the destination
    /// fails.
    pub async fn finish(mut self) -> Result<W, WriteError> {
        match (self.progress, self.form) {
            (Progress::Nothing, _) => return Err(WriteError::Order),
            (Progress::Stopped, _) => return Err(WriteError::Stopped),
            (_, DocumentForm::Lines) => {}
            (Progress::Header, DocumentForm::Pretty) => self.output.text().push_str("]\n}\n"),
            (Progress::Axioms, DocumentForm::Pretty) => {
                self.output.text().push_str("\n  ]\n}\n");
            }
        }
        self.output.flush().await?;
        Ok(self.output.into_sink())
    }

    fn stop_on_error(&mut self, result: std::io::Result<()>) -> Result<(), WriteError> {
        result.map_err(|error| {
            self.progress = Progress::Stopped;
            WriteError::Io(error)
        })
    }
}
