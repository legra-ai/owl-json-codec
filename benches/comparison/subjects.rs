//! The measured operations.

use owl_functional_codec::Event;
use owl_json_codec::DocumentForm;

use crate::{
    codec::{Codec, Document},
    corpus::Corpus,
};

/// One measured operation.
#[derive(Clone, Copy)]
pub enum Subject {
    ReadFunctional,
    ReadLines,
    ReadPretty,
    WriteFunctional,
    WriteLines,
    WritePretty,
    WriteCanonical,
    WriteCanonicalAnonymous,
}

/// The values a writer starts from, prepared outside the measurement.
pub enum Input {
    Text,
    Events(Vec<Event>),
    Document(Box<Document>),
}

impl Subject {
    pub const ALL: [Self; 8] = [
        Self::ReadFunctional,
        Self::ReadLines,
        Self::ReadPretty,
        Self::WriteFunctional,
        Self::WriteLines,
        Self::WritePretty,
        Self::WriteCanonical,
        Self::WriteCanonicalAnonymous,
    ];

    /// The subject chosen by its index in `ALL` through `BENCH_SUBJECT`.
    pub fn from_env() -> Option<Self> {
        let index: usize = std::env::var("BENCH_SUBJECT").ok()?.parse().ok()?;
        Self::ALL.get(index).copied()
    }

    pub fn operation(self) -> &'static str {
        match self {
            Self::ReadFunctional | Self::ReadLines | Self::ReadPretty => "read",
            _ => "write",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ReadFunctional | Self::WriteFunctional => "owl-functional-codec",
            Self::ReadLines | Self::WriteLines => "owl-json-codec lines",
            Self::ReadPretty | Self::WritePretty => "owl-json-codec pretty",
            Self::WriteCanonical => "owl-json-codec canonical",
            Self::WriteCanonicalAnonymous => "... anonymous individuals",
        }
    }

    /// The document read, or the one equal to what is written. The canonical
    /// form has full IRIs and is larger than the line form given here.
    pub fn document(self, corpus: &Corpus) -> &str {
        match self {
            Self::ReadFunctional | Self::WriteFunctional => corpus.functional(),
            Self::ReadLines | Self::WriteLines | Self::WriteCanonical => corpus.lines(),
            Self::ReadPretty | Self::WritePretty => corpus.pretty(),
            Self::WriteCanonicalAnonymous => corpus.anonymous(),
        }
    }

    pub fn axioms(self, corpus: &Corpus) -> usize {
        match self {
            Self::WriteCanonicalAnonymous => corpus.anonymous_axioms(),
            _ => corpus.axioms(),
        }
    }

    pub fn prepare(self, codec: &Codec, corpus: &Corpus) -> Input {
        match self {
            Self::WriteFunctional => Input::Events(codec.events(corpus.functional())),
            Self::WriteLines | Self::WritePretty | Self::WriteCanonical => {
                Input::Document(Box::new(codec.document(corpus.lines())))
            }
            Self::WriteCanonicalAnonymous => {
                Input::Document(Box::new(codec.document(corpus.anonymous())))
            }
            _ => Input::Text,
        }
    }

    pub fn execute(self, codec: &Codec, input: &Input, corpus: &Corpus) {
        match (self, input) {
            (Self::ReadFunctional, _) => {
                assert_eq!(codec.count_functional(corpus.functional()), corpus.axioms());
            }
            (Self::ReadLines | Self::ReadPretty, _) => {
                assert_eq!(codec.count_json(self.document(corpus)), corpus.axioms());
            }
            (Self::WriteFunctional, Input::Events(events)) => codec.write_functional(events),
            (Self::WriteLines, Input::Document(document)) => {
                codec.write(document, DocumentForm::Lines, tokio::io::sink());
            }
            (Self::WritePretty, Input::Document(document)) => {
                codec.write(document, DocumentForm::Pretty, tokio::io::sink());
            }
            (Self::WriteCanonical | Self::WriteCanonicalAnonymous, Input::Document(document)) => {
                codec.write_canonical(document)
            }
            _ => unreachable!("prepare supplies the matching input"),
        }
    }
}
