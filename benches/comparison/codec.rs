//! The compared codecs, driven through their async API.

use std::{num::NonZeroUsize, sync::Arc};

use iri_rfc3987::Iri;
use owl_functional_codec::{Event, FunctionalReader, FunctionalWriter, Limits, WriteLimits};
use owl_json_codec::{
    AxiomEntry, CanonicalWriter, DocumentForm, Header, OwlJsonReader, OwlJsonWriter, Prefixes,
    ReadOptions,
};
use sort_governor::{SortSpec, SorterConfig, SorterHandle, StaticPressure};
use tokio::runtime::Runtime;

/// The codecs with the runtime and the sorter they share.
pub struct Codec {
    runtime: Runtime,
    sorter: SorterHandle,
    _scratch: tempfile::TempDir,
}

/// A document in memory, from which the writers start.
pub struct Document {
    pub header: Header,
    pub entries: Vec<AxiomEntry>,
}

impl Codec {
    pub fn new() -> Self {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current-thread runtime");
        let scratch = tempfile::tempdir().expect("scratch directory");
        let sorter = {
            let _entered = runtime.enter();
            let pressure = Arc::new(StaticPressure::new(1 << 30, 0));
            let config = SorterConfig::from_fd_limit(256);
            SorterHandle::spawn(config, 160, pressure, scratch.path().to_owned())
        };
        Self {
            runtime,
            sorter,
            _scratch: scratch,
        }
    }

    fn size(value: usize) -> NonZeroUsize {
        NonZeroUsize::new(value).expect("nonzero bound")
    }

    fn functional_reader(text: &str) -> FunctionalReader<&[u8]> {
        let limits = Limits {
            token_bytes: Self::size(4096),
            prefixes: 16,
        };
        FunctionalReader::new(text.as_bytes(), limits)
    }

    fn json_reader(text: &str) -> OwlJsonReader<&[u8]> {
        let scope = Iri::known("urn:bench:document");
        OwlJsonReader::new(text.as_bytes(), scope, ReadOptions::default())
    }

    /// Stream a functional document and count its axioms.
    pub fn count_functional(&self, text: &str) -> usize {
        self.runtime.block_on(async {
            let mut reader = Self::functional_reader(text);
            let mut axioms = 0;
            while let Some(event) = reader.next_event().await.expect("corpus reads") {
                axioms += usize::from(matches!(event, Event::Axiom(_)));
            }
            axioms
        })
    }

    /// Stream an OWL/JSON document and count its axioms.
    pub fn count_json(&self, text: &str) -> usize {
        self.runtime.block_on(async {
            let mut reader = Self::json_reader(text);
            let mut axioms = 0;
            while reader.next_axiom().await.expect("corpus reads").is_some() {
                axioms += 1;
            }
            axioms
        })
    }

    /// Read every functional event into memory.
    pub fn events(&self, text: &str) -> Vec<Event> {
        self.runtime.block_on(async {
            let mut reader = Self::functional_reader(text);
            let mut events = Vec::new();
            while let Some(event) = reader.next_event().await.expect("corpus reads") {
                events.push(event);
            }
            events
        })
    }

    /// Read an OWL/JSON document into memory.
    pub fn document(&self, text: &str) -> Document {
        self.runtime.block_on(async {
            let mut reader = Self::json_reader(text);
            let header = reader.header().await.expect("corpus reads").clone();
            let mut entries = Vec::new();
            while let Some(entry) = reader.next_axiom().await.expect("corpus reads") {
                entries.push(entry);
            }
            Document { header, entries }
        })
    }

    /// Write functional events.
    pub fn write_functional(&self, events: &[Event]) {
        self.runtime.block_on(async {
            let limits = WriteLimits {
                event_bytes: Self::size(1 << 16),
                prefixes: 16,
            };
            let mut writer = FunctionalWriter::new(tokio::io::sink(), limits);
            for event in events {
                writer.write_event(event).await.expect("corpus writes");
            }
        });
    }

    /// Write an OWL/JSON document to `sink` and return it.
    pub fn write<W: tokio::io::AsyncWrite + Unpin>(
        &self,
        document: &Document,
        form: DocumentForm,
        sink: W,
    ) -> W {
        self.runtime.block_on(async {
            let mut writer = OwlJsonWriter::new(sink, form);
            writer
                .write_header(&document.header)
                .await
                .expect("corpus writes");
            for entry in &document.entries {
                writer.write_entry(entry).await.expect("corpus writes");
            }
            writer.finish().await.expect("corpus writes")
        })
    }

    /// Write the canonical form. The sort is told nothing about the size.
    pub fn write_canonical(&self, document: &Document) {
        self.runtime.block_on(async {
            let unknown = SortSpec::new(0, 0);
            let mut writer = CanonicalWriter::new(&self.sorter, &document.header, unknown)
                .await
                .expect("corpus writes");
            for entry in &document.entries {
                writer.push_entry(entry).await.expect("corpus writes");
            }
            writer
                .finish(tokio::io::sink())
                .await
                .expect("corpus writes");
        });
    }

    /// The functional document `text` as OWL/JSON.
    pub fn convert(&self, text: &str, form: DocumentForm) -> String {
        let mut prefixes = Prefixes::default();
        let mut header = Header::default();
        let mut entries = Vec::new();
        for event in self.events(text) {
            match event {
                Event::Prefix { name, namespace } => {
                    let name = name.trim_end_matches(':');
                    prefixes.declare(name, namespace).expect("a prefix");
                }
                Event::Ontology(id) => header = Header::new(id),
                Event::Axiom(axiom) => entries.push((*axiom).into()),
                _ => {}
            }
        }
        let header = header.with_prefixes(prefixes);
        let document = Document { header, entries };
        String::from_utf8(self.write(&document, form, Vec::new())).expect("UTF-8")
    }
}
