//! Helpers shared by the integration tests.
#![allow(dead_code, reason = "each test binary uses a part")]

pub mod canonical;

use std::{
    path::{Path, PathBuf},
    pin::Pin,
    task::{Context, Poll},
};

use iri_rfc3987::Iri;
use owl_json_codec::{
    AxiomEntry, DocumentForm, GraphHandling, Header, Notice, OwlJsonReader, OwlJsonWriter,
    ReadError, ReadOptions, WriteError,
};
use tokio::io::{AsyncRead, ReadBuf};

/// Everything a document holds.
#[derive(Debug, PartialEq)]
pub struct Document {
    pub header: Header,
    pub entries: Vec<AxiomEntry>,
    pub notices: Vec<Notice>,
}

pub fn scope() -> Iri<String> {
    Iri::known("urn:test:document")
}

pub async fn read_from(
    source: impl AsyncRead + Unpin,
    options: ReadOptions,
) -> Result<Document, ReadError> {
    let mut reader = OwlJsonReader::new(source, scope(), options);
    let header = reader.header().await?.clone();
    let mut entries = Vec::new();
    while let Some(entry) = reader.next_axiom().await? {
        entries.push(entry);
    }
    assert!(reader.next_axiom().await?.is_none(), "the end is final");
    Ok(Document {
        header,
        entries,
        notices: reader.notices().to_vec(),
    })
}

/// Read `bytes` at once and one byte at a time, and require equal results.
pub async fn read_with(bytes: &[u8], options: ReadOptions) -> Result<Document, ReadError> {
    let whole = read_from(bytes, options).await;
    let trickled = read_from(Trickle::new(bytes), options).await;
    assert_eq!(
        format!("{whole:?}"),
        format!("{trickled:?}"),
        "one byte at a time"
    );
    whole
}

pub async fn read(text: &str) -> Result<Document, ReadError> {
    read_with(text.as_bytes(), ReadOptions::default()).await
}

/// A source that yields one byte per read and is pending before each.
pub struct Trickle<'a> {
    bytes: &'a [u8],
    ready: bool,
}

impl<'a> Trickle<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            ready: false,
        }
    }
}

impl AsyncRead for Trickle<'_> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        self.ready = !self.ready;
        if self.ready {
            context.waker().wake_by_ref();
            return Poll::Pending;
        }
        if let Some((&first, rest)) = self.bytes.split_first() {
            buffer.put_slice(&[first]);
            self.bytes = rest;
        }
        Poll::Ready(Ok(()))
    }
}

/// The files in a directory of this crate, sorted by name.
pub fn files(directory: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(directory);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&root)
        .unwrap_or_else(|error| panic!("{}: {error}", root.display()))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "owj" || extension == "owjl")
        })
        .collect();
    files.sort();
    files
}

pub fn name(path: &Path) -> String {
    path.file_name()
        .expect("file name")
        .to_string_lossy()
        .into_owned()
}

/// Write `document` in `form`.
pub async fn write(document: &Document, form: DocumentForm) -> Result<String, WriteError> {
    let mut writer = OwlJsonWriter::new(Vec::new(), form);
    writer.write_header(&document.header).await?;
    for entry in &document.entries {
        writer.write_entry(entry).await?;
    }
    Ok(String::from_utf8(writer.finish().await?).expect("UTF-8"))
}

/// Read a document that may have named graphs, and keep them.
pub async fn read_graphs(text: &str) -> Result<Document, ReadError> {
    let options = ReadOptions::default().with_graphs(GraphHandling::Preserve);
    read_from(text.as_bytes(), options).await
}
