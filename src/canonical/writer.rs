//! The canonical writer.

use std::collections::HashMap;

use futures_util::StreamExt;
use iri_rfc3987::Iri;
use owl_structural_model::Axiom;
use serde::{Deserialize, Serialize};
use sort_governor::{SortSession, SortSpec, SorterHandle};
use tokio::io::AsyncWrite;

use super::{
    line::{LineKey, MaskedLine},
    numbering::{LineNumbers, Numbering},
};
use crate::{
    AxiomEntry, AxiomGraph, Extension, Header, Limits, NestingDepth, Prefixes, WriteError,
    json::TextEnd,
    parse::{AxiomPlace, Context, Parser},
    render::{Labels, Occurrence, Renderer},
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
/// Anonymous individuals are renamed by their first occurrence. When that
/// does not tell two of them apart, `finish` fails with error `E23` and
/// writes nothing.
pub struct CanonicalWriter {
    sorter: SorterHandle,
    estimate: SortSpec,
    lines: SortSession<LineKey, MaskedLine>,
    header: Header,
    header_text: String,
    // bounded: the anonymous individuals of one header.
    header_labels: Vec<Occurrence>,
    scope: Option<Iri<String>>,
    /// The number of labels in axioms.
    labels: u64,
}

/// An axiom line that still needs its numbers.
#[derive(Serialize, Deserialize)]
struct PendingLine {
    source: String,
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
        let mut header_text = String::new();
        let mut renderer =
            Renderer::canonical(&mut header_text, Labels::Mask(Vec::new()), &mut scope);
        renderer.header(header)?;
        let header_labels = match renderer.into_labels() {
            Labels::Mask(labels) => labels,
            Labels::Keep | Labels::Number(_) => Vec::new(),
        };
        let estimate = estimate.with_dedup(true).labelled("owl-json-lines");
        let lease = sorter.submit(estimate.clone()).await?;
        Ok(Self {
            sorter: sorter.clone(),
            estimate,
            lines: lease.into_session(true),
            header: header.clone(),
            header_text,
            header_labels,
            scope,
            labels: 0,
        })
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
        let line = self.masked(axiom, graph)?;
        self.labels += line.labels.len() as u64;
        let retained = line.retained();
        self.lines
            .push_with_size(line.key(), line, retained)
            .await?;
        Ok(())
    }

    fn masked(&mut self, axiom: &Axiom, graph: &AxiomGraph) -> Result<MaskedLine, WriteError> {
        let mut text = String::new();
        let labels = Labels::Mask(Vec::new());
        let mut renderer = Renderer::canonical(&mut text, labels, &mut self.scope);
        renderer.axiom(axiom, graph)?;
        let labels = match renderer.into_labels() {
            Labels::Mask(labels) => labels,
            Labels::Keep | Labels::Number(_) => Vec::new(),
        };
        let mut source = String::new();
        if !labels.is_empty() {
            Renderer::canonical(&mut source, Labels::Keep, &mut self.scope).axiom(axiom, graph)?;
        }
        Ok(MaskedLine {
            text,
            labels,
            source,
        })
    }

    /// Write the document to `sink`, flush it and return it.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] when the sort or the destination fails, and for
    /// anonymous individuals that cannot be told apart.
    pub async fn finish<W: AsyncWrite + Unpin>(mut self, sink: W) -> Result<W, WriteError> {
        let mut output = Output::new(sink);
        if self.labels == 0 && self.header_labels.is_empty() {
            Self::append(&mut output, &self.header_text).await?;
            let mut lines = self.lines.finish().await?;
            while let Some(line) = lines.next().await {
                Self::append(&mut output, &line?.text).await?;
            }
        } else {
            self.finish_numbered(&mut output).await?;
        }
        output.flush().await?;
        Ok(output.into_sink())
    }

    /// Number the labels, then sort the lines again with their numbers.
    async fn finish_numbered<W: AsyncWrite + Unpin>(
        &mut self,
        output: &mut Output<W>,
    ) -> Result<(), WriteError> {
        let rows = self.labels + self.header_labels.len() as u64;
        let sorter = self.sorter.clone();
        let mut numbering = Numbering::new(&sorter, rows).await?;
        numbering.add(0, &self.header_labels).await?;
        let mut sorted: SortSession<String, String> = sorter
            .submit(self.estimate.clone())
            .await?
            .into_session(true);
        let mut pending = sorter.replay_writer::<PendingLine>().await?;

        let mut count = 0;
        let mut previous: Option<MaskedLine> = None;
        let mut lines = self.lines.finish().await?;
        loop {
            let mut next = lines.next().await.transpose()?;
            if let (Some(before), Some(after)) = (&mut previous, &mut next)
                && before.text == after.text
            {
                before.tie();
                after.tie();
            }
            let done = next.is_none();
            if let Some(line) = std::mem::replace(&mut previous, next) {
                if line.labels.is_empty() {
                    Self::sort_line(&mut sorted, line.text).await?;
                } else {
                    count += 1;
                    numbering.add(count, &line.labels).await?;
                    let retained = size_of::<PendingLine>() + line.source.len();
                    let line = PendingLine {
                        source: line.source,
                    };
                    pending.append_with_size(line, retained).await?;
                }
            }
            if done {
                break;
            }
        }

        let replay = pending.seal().await?;
        let mut numbers: LineNumbers = numbering.finish().await?;
        let header_numbers = numbers.of(0).await?;
        let header = self.numbered_header(header_numbers)?;
        let mut cursor = replay.cursor();
        let mut line = 0;
        while let Some(PendingLine { source }) = cursor.next().await? {
            line += 1;
            let text = Self::numbered_line(&source, numbers.of(line).await?)?;
            Self::sort_line(&mut sorted, text).await?;
        }
        drop(cursor);
        replay.close().await?;

        Self::append(output, &header).await?;
        let mut lines = sorted.finish().await?;
        while let Some(line) = lines.next().await {
            Self::append(output, &line?).await?;
        }
        Ok(())
    }

    async fn sort_line(
        sorted: &mut SortSession<String, String>,
        text: String,
    ) -> Result<(), WriteError> {
        let retained = 2 * (size_of::<String>() + text.len());
        sorted.push_with_size(text.clone(), text, retained).await?;
        Ok(())
    }

    fn numbered_header(&self, numbers: HashMap<String, u64>) -> Result<String, WriteError> {
        let mut text = String::new();
        Renderer::canonical(&mut text, Labels::Number(numbers), &mut None).header(&self.header)?;
        Ok(text)
    }

    /// Read an axiom back from its own canonical text and write it with
    /// numbers for labels, which may change the order of its sets.
    fn numbered_line(source: &str, numbers: HashMap<String, u64>) -> Result<String, WriteError> {
        let limits = Limits {
            operands: std::num::NonZeroUsize::MAX,
            nesting_depth: NestingDepth::MAX,
            ..Limits::default()
        };
        let scope = Iri::known("urn:owl-json:document");
        let context = Context {
            prefixes: &Prefixes::default(),
            scope: &scope,
            limits: &limits,
            graphs: true,
        };
        // The text was written by this crate, so only its depth can be wrong.
        let entry = Parser::new(source.as_bytes(), TextEnd::Complete, context)
            .axiom_entry(AxiomPlace::Line)
            .map_err(|_| WriteError::NestingDepth)?;
        let mut text = String::new();
        Renderer::canonical(&mut text, Labels::Number(numbers), &mut None)
            .axiom(entry.axiom(), entry.graph())?;
        Ok(text)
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
