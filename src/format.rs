//! OWL/JSON for a program that takes any ontology format.

use std::collections::VecDeque;

use owl_structural_model::{
    DeclarationContext, DocumentBytes, DocumentEvent, DocumentItem, DocumentSyntax, EventItems,
    EventReader, FormatError, FormatInput, ImportIri, OntologyFormat, OpenedDocument, Pulled,
};
use rdf_structural_model::DocumentPosition;
use thiserror::Error;
use tokio::io::AsyncRead;

use crate::{
    DocumentError, ErrorKind, Header, ImportEntry, ImportLocation, OwlJsonReader, ReadError,
    ReadOptions,
};

/// Reads OWL/JSON, in the pretty form and the line form, for a loader or a tool
/// that takes any [`OntologyFormat`].
///
/// Blank nodes are scoped to their document. The options are the default ones,
/// so a document with named graphs is an error (`E21`). An import keeps the
/// locations that the document states for it; nothing opens them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OwlJsonFormat;

impl OntologyFormat for OwlJsonFormat {
    type Items<S, D>
        = EventItems<Pulled<'static, DocumentEvent>>
    where
        S: DocumentBytes + 'static,
        D: DeclarationContext + 'static;

    fn reads(&self, syntax: DocumentSyntax) -> bool {
        syntax == DocumentSyntax::OwlJson
    }

    async fn open<S, D>(
        &self,
        mut input: FormatInput<'_, S>,
        _: D,
    ) -> Result<OpenedDocument<Self::Items<S, D>>, FormatError>
    where
        S: DocumentBytes + 'static,
        D: DeclarationContext + 'static,
    {
        let scope = input.location().iri().clone();
        let mut reader = OwlJsonReader::new(input.read().await?, scope, ReadOptions::default());
        let header = events(reader.header().await?);
        OpenedDocument::from_reader(Events { header, reader }).await
    }
}

impl From<&ImportEntry> for ImportIri {
    fn from(entry: &ImportEntry) -> Self {
        let locations = entry.locations().iter().map(ImportLocation::reference);
        Self::new(entry.iri().clone()).with_stated_locations(locations.cloned())
    }
}

/// What `header` says, as events.
fn events(header: &Header) -> VecDeque<DocumentEvent> {
    // bounded: the header of one document, within the limits of the reader.
    let mut events = VecDeque::from([DocumentEvent::Ontology(header.ontology_id().clone())]);
    let imports = header.imports().iter().map(ImportIri::from);
    events.extend(imports.map(DocumentEvent::Import));
    let annotations = header.annotations().iter().cloned().map(Box::new);
    events.extend(
        annotations
            .map(|annotation| DocumentEvent::Item(DocumentItem::OntologyAnnotation(annotation))),
    );
    events
}

/// The events of one document: those of its header, then its axioms.
struct Events<R> {
    header: VecDeque<DocumentEvent>,
    reader: OwlJsonReader<R>,
}

impl<R: AsyncRead + Send + Unpin> EventReader for Events<R> {
    async fn next_event(&mut self) -> Result<Option<DocumentEvent>, FormatError> {
        if let Some(event) = self.header.pop_front() {
            return Ok(Some(event));
        }
        let entry = self.reader.next_axiom().await?;
        Ok(entry.map(|entry| DocumentEvent::Item(DocumentItem::Axiom(entry.into_axiom()))))
    }
}

/// The error of a document in a [`FormatError`], which says the line itself:
/// the message is the code, the JSON path and what is wrong.
#[derive(Debug, Error)]
#[error("{}, {}: {}", .0.code(), .0.path(), .0.kind())]
pub struct PlacedError(Box<DocumentError>);

impl PlacedError {
    /// The error with its place.
    #[must_use]
    pub fn document(&self) -> &DocumentError {
        &self.0
    }
}

impl From<ReadError> for FormatError {
    fn from(error: ReadError) -> Self {
        let error = match error {
            ReadError::Document(error) => error,
            ReadError::Io(error) => return Self::read_failed(error),
            ReadError::Stopped => return Self::decode(error),
        };
        let limit = matches!(error.kind(), ErrorKind::Limit(_));
        let of_its_kind = |cause: Box<dyn std::error::Error + Send + Sync>| {
            if limit {
                Self::limit(cause)
            } else {
                Self::decode(cause)
            }
        };
        let place = error.position();
        match place.line() {
            Some(line) => of_its_kind(PlacedError(error).into())
                .at(Some(DocumentPosition::new(place.offset(), line))),
            None => of_its_kind(ReadError::Document(error).into()),
        }
    }
}
