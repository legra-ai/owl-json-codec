//! The header value.

use owl_structural_model::{Annotation, OntologyId};

use super::{Extension, ImportEntry, Prefixes};

/// The format version this crate reads and writes.
pub const FORMAT_VERSION: &str = "1";

/// The header of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    // bounded: at most one entry per known extension.
    extensions: Vec<Extension>,
    prefixes: Prefixes,
    ontology: OntologyId,
    // bounded: the imports one header line states.
    imports: Vec<ImportEntry>,
    // bounded: the annotations one header line states.
    annotations: Vec<Annotation>,
}

impl Default for Header {
    fn default() -> Self {
        Self::new(OntologyId::anonymous())
    }
}

impl Header {
    /// A header of `ontology` with nothing else.
    #[must_use]
    pub fn new(ontology: OntologyId) -> Self {
        Self {
            extensions: Vec::new(),
            prefixes: Prefixes::default(),
            ontology,
            imports: Vec::new(),
            annotations: Vec::new(),
        }
    }

    /// The same header with `extension` declared.
    #[must_use]
    pub fn with_extension(mut self, extension: Extension) -> Self {
        self.push_extension(extension);
        self
    }

    /// The same header for the ontology `id`.
    #[must_use]
    pub fn with_ontology_id(mut self, id: OntologyId) -> Self {
        self.ontology = id;
        self
    }

    /// The same header with these prefixes.
    #[must_use]
    pub fn with_prefixes(mut self, prefixes: Prefixes) -> Self {
        self.prefixes = prefixes;
        self
    }

    /// The same header with one more import.
    #[must_use]
    pub fn with_import(mut self, import: ImportEntry) -> Self {
        self.push_import(import);
        self
    }

    /// The same header with one more ontology annotation.
    #[must_use]
    pub fn with_annotation(mut self, annotation: Annotation) -> Self {
        self.push_annotation(annotation);
        self
    }

    pub(crate) fn push_extension(&mut self, extension: Extension) {
        if !self.declares(extension) {
            self.extensions.push(extension);
        }
    }

    pub(crate) fn push_import(&mut self, import: ImportEntry) {
        self.imports.push(import);
    }

    pub(crate) fn push_annotation(&mut self, annotation: Annotation) {
        self.annotations.push(annotation);
    }

    /// The declared extensions, in document order.
    #[must_use]
    pub fn extensions(&self) -> &[Extension] {
        &self.extensions
    }

    /// Whether the header declares `extension`.
    #[must_use]
    pub fn declares(&self, extension: Extension) -> bool {
        self.extensions.contains(&extension)
    }

    /// The prefixes of the document.
    #[must_use]
    pub fn prefixes(&self) -> &Prefixes {
        &self.prefixes
    }

    /// The ontology IRI and version IRI.
    #[must_use]
    pub fn ontology_id(&self) -> &OntologyId {
        &self.ontology
    }

    /// The import entries, in document order.
    #[must_use]
    pub fn imports(&self) -> &[ImportEntry] {
        &self.imports
    }

    /// The ontology annotations, in document order.
    #[must_use]
    pub fn annotations(&self) -> &[Annotation] {
        &self.annotations
    }
}
