//! Lines of the canonical form, before and after labels are replaced.

use std::mem::size_of;

use iri_rfc3987::Iri;
use serde::{Deserialize, Serialize};

use crate::{
    AxiomEntry, Header, Limits, NestingDepth, Prefixes, WriteError,
    json::TextEnd,
    parse::{AxiomPlace, Context, HeaderText, Parser},
    render::{Collected, Found, Labels, Renderer, Token},
};

/// The number of the header. Axioms are numbered from 1.
pub(super) const HEADER: u64 = 0;

/// A header or axiom in canonical text with the labels of the document.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Line {
    pub(super) text: String,
    /// The distinct labels, sorted.
    // bounded: the anonymous individuals of one axiom or header.
    pub(super) labels: Vec<String>,
    /// Every place of a label in the text, or `None` when a label is part of
    /// a set, whose order depends on the labels.
    // bounded: the places of the labels in one axiom or header.
    spots: Option<Vec<Spot>>,
}

/// Where a label stands in the text.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Spot {
    /// The offset after `_:`.
    at: usize,
    /// The index of the label.
    label: usize,
}

/// A line whose labels can be replaced, any number of times.
pub(super) struct Sentence {
    line: Line,
    value: Value,
}

/// What a line is rendered from.
enum Value {
    /// Its own text.
    Text,
    Axiom(Box<AxiomEntry>),
    Header(Box<Header>),
}

impl Line {
    pub(super) fn new(text: String, collected: Collected) -> Self {
        let Collected { found, in_set } = collected;
        let mut labels: Vec<String> = found.iter().map(|found| found.label.clone()).collect();
        labels.sort_unstable();
        labels.dedup();
        let spot = |found: Found| Spot {
            at: found.at,
            label: labels
                .binary_search(&found.label)
                .expect("every label is in the list"),
        };
        let spots = (!in_set).then(|| found.into_iter().map(spot).collect());
        Self {
            text,
            labels,
            spots,
        }
    }

    /// The bytes that the line keeps in memory.
    pub(super) fn retained(&self) -> usize {
        let labels: usize = self
            .labels
            .iter()
            .map(|label| size_of::<String>() + label.len())
            .sum();
        let spots = self.spots.as_ref().map_or(0, Vec::len) * size_of::<Spot>();
        size_of::<Self>() + self.text.len() + labels + spots
    }

    /// Prepare to replace the labels of line `number`.
    pub(super) fn open(self, number: u64) -> Result<Sentence, WriteError> {
        let value = match (&self.spots, number) {
            (Some(_), _) => Value::Text,
            (None, number) => self.parse(number)?,
        };
        Ok(Sentence { line: self, value })
    }

    /// Read line `number` back from its own canonical text, which has no
    /// duplicates in its sets.
    fn parse(&self, number: u64) -> Result<Value, WriteError> {
        let limits = Limits {
            operands: std::num::NonZeroUsize::MAX,
            nesting_depth: NestingDepth::MAX,
            ..Limits::default()
        };
        let scope = Iri::known("urn:owl-json:document");
        // The text was written by this crate, so only its depth can be wrong.
        if number == HEADER {
            let text = HeaderText {
                bytes: self.text.as_bytes(),
                end: TextEnd::Complete,
                scope: &scope,
                limits: &limits,
            };
            let (header, _) = text.read().map_err(|_| WriteError::NestingDepth)?;
            return Ok(Value::Header(Box::new(header)));
        }
        let context = Context {
            prefixes: &Prefixes::default(),
            scope: &scope,
            limits: &limits,
            graphs: true,
        };
        let entry = Parser::new(self.text.as_bytes(), TextEnd::Complete, context)
            .axiom_entry(AxiomPlace::Line)
            .map_err(|_| WriteError::NestingDepth)?;
        Ok(Value::Axiom(Box::new(entry)))
    }
}

impl Sentence {
    pub(super) fn line(&self) -> &Line {
        &self.line
    }

    /// The line without its value.
    pub(super) fn into_line(self) -> Line {
        self.line
    }

    /// The text with `tokens` in the place of the labels, in their order.
    pub(super) fn with(&self, tokens: &[Token]) -> Result<String, WriteError> {
        Ok(self.with_places(tokens)?.0)
    }

    /// As [`Self::with`], and the index of the label at every place of a token,
    /// in the order of the text.
    pub(super) fn with_places(&self, tokens: &[Token]) -> Result<(String, Vec<usize>), WriteError> {
        let mut out = String::with_capacity(self.line.text.len() + 64);
        if let Value::Text = self.value {
            self.splice(tokens, &mut out);
            let spots = self.line.spots.iter().flatten();
            return Ok((out, spots.map(|spot| spot.label).collect()));
        }
        let labels = Labels::Tokens {
            labels: &self.line.labels,
            tokens,
            written: Vec::new(),
        };
        let mut scope = None;
        let mut renderer = Renderer::canonical(&mut out, labels, &mut scope);
        match &self.value {
            Value::Axiom(entry) => renderer.axiom(entry.axiom(), entry.graph())?,
            Value::Header(header) => renderer.header(header)?,
            Value::Text => {}
        }
        let written = match renderer.into_labels() {
            Labels::Tokens { written, .. } => written,
            Labels::Keep | Labels::Collect(_) => Vec::new(),
        };
        Ok((out, written))
    }

    fn splice(&self, tokens: &[Token], out: &mut String) {
        use std::fmt::Write;

        let mut copied = 0;
        for spot in self.line.spots.iter().flatten() {
            out.push_str(&self.line.text[copied..spot.at]);
            write!(out, "{}", tokens[spot.label]).expect("a String accepts all text");
            copied = spot.at + self.line.labels[spot.label].len();
        }
        out.push_str(&self.line.text[copied..]);
    }
}
