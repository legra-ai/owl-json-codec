//! The canonical writer.

use futures_util::StreamExt;
use iri_rfc3987::Iri;
use owl_structural_model::Axiom;
use sort_governor::{SortSession, SortSpec, SorterHandle};
use tokio::io::AsyncWrite;

use super::{
    CanonicalLimits,
    line::{HEADER, Line},
    numbering::FirstDegree,
};
use crate::{
    AxiomEntry, AxiomGraph, Extension, Header, WriteError,
    render::{Rendered, Renderer},
    writer::Output,
};

/// Writes the canonical form: two documents are structurally equivalent
/// exactly when their canonical forms are byte-identical.
///
/// The axioms are sorted through a process-wide [`SorterHandle`], in memory
/// when they are few and on disk otherwise, so they need not fit in memory.
/// Nothing is written before [`finish`](Self::finish), because any axiom may
/// turn out to be the first.
///
/// Anonymous individuals get labels that follow from what the document says
/// about them and their neighbours. In rare documents, most of them made on
/// purpose, that takes more work than [`CanonicalLimits`] allow. `finish` then
/// fails with error `E23` and writes nothing.
///
/// A push whose future is dropped while the sort writes to disk stops the
/// writer: every later call fails with
/// [`SorterError::SessionFailed`](sort_governor::SorterError::SessionFailed),
/// so lines are never missing silently.
pub struct CanonicalWriter {
    sorter: SorterHandle,
    estimate: SortSpec,
    /// The lines by their text with the labels of the document.
    lines: SortSession<String, Line>,
    header: Header,
    header_line: Line,
    scope: Option<Iri<String>>,
    /// The number of labels in all lines.
    labels: u64,
    limits: CanonicalLimits,
}

impl CanonicalWriter {
    /// Start a document with `header`. The sort expects about `estimate`
    /// axioms and bytes. `SortSpec::new(0, 0)` means unknown.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] when the header has no OWL/JSON form or the
    /// sort is not admitted.
    pub async fn new(
        sorter: &SorterHandle,
        header: &Header,
        estimate: SortSpec,
    ) -> Result<Self, WriteError> {
        let mut scope = None;
        let (_, header_line) = Self::line(&mut scope, |renderer| renderer.header(header))?;
        let estimate = estimate.with_dedup(true).labelled("owl-json-lines");
        let lease = sorter.submit(estimate.clone()).await?;
        Ok(Self {
            sorter: sorter.clone(),
            estimate,
            lines: lease.into_session(true),
            header: header.clone(),
            labels: header_line.labels.len() as u64,
            header_line,
            scope,
            limits: CanonicalLimits::default(),
        })
    }

    /// Replace the limits on labelling anonymous individuals.
    #[must_use]
    pub fn with_limits(mut self, limits: CanonicalLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Add an axiom of the default graph.
    ///
    /// # Errors
    ///
    /// As [`push_entry`](Self::push_entry).
    pub async fn push_axiom(&mut self, axiom: &Axiom) -> Result<(), WriteError> {
        self.push(axiom, &AxiomGraph::Default).await
    }

    /// Add an axiom with its graph.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] for a value that has no OWL/JSON form, and when
    /// the sort fails.
    pub async fn push_entry(&mut self, entry: &AxiomEntry) -> Result<(), WriteError> {
        self.push(entry.axiom(), entry.graph()).await
    }

    async fn push(&mut self, axiom: &Axiom, graph: &AxiomGraph) -> Result<(), WriteError> {
        if *graph != AxiomGraph::Default && !self.header.declares(Extension::Graph) {
            return Err(WriteError::UndeclaredGraph);
        }
        let (text, line) = Self::line(&mut self.scope, |renderer| renderer.axiom(axiom, graph))?;
        self.labels += line.labels.len() as u64;
        let retained = line.retained() + size_of::<String>() + text.len();
        self.lines.push_with_size(text, line, retained).await?;
        Ok(())
    }

    /// The text with the labels of the document, and the line.
    fn line(
        scope: &mut Option<Iri<String>>,
        render: impl FnOnce(&mut Renderer<'_>) -> Rendered,
    ) -> Result<(String, Line), WriteError> {
        let mut text = String::new();
        let mut renderer = Renderer::canonical(&mut text, scope);
        render(&mut renderer)?;
        let collected = renderer.into_collected();
        let line = Line::new(&text, collected);
        Ok((text, line))
    }

    /// Write the document to `sink`, flush it and return it.
    ///
    /// Dropping the pending future gives up the writer. The destination may
    /// then hold only the start of the document.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] when the sort or the destination fails, and when
    /// labelling the anonymous individuals exceeds a limit.
    pub async fn finish<W: AsyncWrite + Unpin>(mut self, sink: W) -> Result<W, WriteError> {
        let mut output = Output::new(sink);
        if self.labels == 0 {
            Self::append(&mut output, &self.header_line.template.text).await?;
            let mut lines = self.lines.finish().await?;
            while let Some(line) = lines.next().await {
                Self::append(&mut output, &line?.template.text).await?;
            }
        } else {
            self.finish_labelled(&mut output).await?;
        }
        output.flush().await?;
        Ok(output.into_sink())
    }

    /// Replace the labels, then sort the lines again.
    async fn finish_labelled<W: AsyncWrite + Unpin>(
        &mut self,
        output: &mut Output<W>,
    ) -> Result<(), WriteError> {
        let mut first = FirstDegree::new(&self.sorter, self.limits, self.labels).await?;
        let mut document = Document {
            header: String::new(),
            lines: self
                .sorter
                .submit(self.estimate.clone())
                .await?
                .into_session(true),
        };
        let header = self.header_line.clone();
        if header.labels.is_empty() {
            document.header = header.template.text;
        } else {
            first.add(HEADER, header).await?;
        }
        let mut number = HEADER;
        let mut lines = self.lines.finish().await?;
        while let Some(line) = lines.next().await {
            let line = line?;
            number += 1;
            if line.labels.is_empty() {
                document.push(number, line.template.text).await?;
            } else {
                first.add(number, line).await?;
            }
        }
        drop(lines);

        let mut stated = first.finish().await?;
        while let Some((number, text)) = stated.next().await? {
            document.push(number, text).await?;
        }
        if let Some(mut ordered) = stated.ties().await? {
            while let Some((number, text)) = ordered.next().await? {
                document.push(number, text).await?;
            }
        }

        Self::append(output, &document.header).await?;
        let mut lines = document.lines.finish().await?;
        while let Some(line) = lines.next().await {
            Self::append(output, &line?).await?;
        }
        Ok(())
    }

    async fn append<W: AsyncWrite + Unpin>(
        output: &mut Output<W>,
        line: &str,
    ) -> Result<(), WriteError> {
        output.ready().await?;
        output.text().push_str(line);
        output.text().push('\n');
        Ok(())
    }
}

/// The final lines.
struct Document {
    header: String,
    lines: SortSession<String, String>,
}

impl Document {
    async fn push(&mut self, number: u64, text: String) -> Result<(), WriteError> {
        if number == HEADER {
            self.header = text;
            return Ok(());
        }
        let retained = 2 * (size_of::<String>() + text.len());
        self.lines
            .push_with_size(text.clone(), text, retained)
            .await?;
        Ok(())
    }
}
