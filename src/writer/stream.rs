//! The writer.

use iri_rfc3987::Iri;
use owl_structural_model::Axiom;
use tokio::io::AsyncWrite;

use super::Output;
use crate::{
    AxiomEntry, AxiomGraph, DocumentForm, Extension, Header, Prefixes, WriteError,
    render::{Layout, Renderer},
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
    /// The one scope of the document's anonymous individuals.
    scope: Option<Iri<String>>,
    /// The compact text of one value, before it is laid out.
    // bounded: one axiom or header.
    compact: String,
}

impl<W: AsyncWrite + Unpin> OwlJsonWriter<W> {
    /// Write a document of `form` to `sink`.
    #[must_use]
    pub fn new(sink: W, form: DocumentForm) -> Self {
        Self {
            output: Output::new(sink),
            form,
            progress: Progress::Nothing,
            prefixes: Prefixes::default(),
            graphs: false,
            scope: None,
            compact: String::new(),
        }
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
        Renderer::plain(&mut self.compact, prefixes, &mut scope).header(header)?;
        let text = self.output.text();
        match self.form {
            DocumentForm::Lines => {
                text.push_str(&self.compact);
                text.push('\n');
            }
            DocumentForm::Pretty => {
                text.push_str("{\n  ");
                Layout::append_members(text, &self.compact, 1);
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
                self.output.text().push('\n');
            }
            DocumentForm::Pretty => {
                self.compact.clear();
                Renderer::plain(&mut self.compact, self.prefixes.as_map(), &mut self.scope)
                    .axiom(axiom, graph)?;
                let text = self.output.text();
                if self.progress == Progress::Axioms {
                    text.push(',');
                }
                text.push_str("\n    ");
                Layout::append(text, &self.compact, 2, 4);
            }
        }
        self.progress = Progress::Axioms;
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
