//! Imports and where to fetch them.

use std::fmt;

use iri_rfc3987::{Iri, IriRef};
use thiserror::Error;

/// An import: the import IRI and the locations its document may be fetched
/// from, in order of preference.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ImportEntry {
    iri: Iri<String>,
    // bounded: the locations of one import entry.
    locations: Vec<ImportLocation>,
}

impl ImportEntry {
    /// An import without locations.
    #[must_use]
    pub fn new(iri: Iri<String>) -> Self {
        Self {
            iri,
            locations: Vec::new(),
        }
    }

    /// The same import with one more, less preferred, location.
    #[must_use]
    pub fn with_location(mut self, location: ImportLocation) -> Self {
        self.locations.push(location);
        self
    }

    /// The import IRI, which identifies the imported ontology document.
    #[must_use]
    pub fn iri(&self) -> &Iri<String> {
        &self.iri
    }

    /// The locations, in order of preference.
    #[must_use]
    pub fn locations(&self) -> &[ImportLocation] {
        &self.locations
    }
}

/// A URL reference (RFC 3986 §4.1), absolute or relative, exactly as written.
///
/// This crate does not resolve or fetch locations.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ImportLocation(IriRef<String>);

/// A location that is not a URL reference.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{0:?} is not a URL reference")]
pub struct LocationError(Box<str>);

impl ImportLocation {
    /// Check `reference` against the RFC 3986 grammar.
    ///
    /// # Errors
    ///
    /// Returns [`LocationError`] when it is empty, is not a URL reference, or
    /// has characters that must be percent-encoded.
    pub fn try_new(reference: &str) -> Result<Self, LocationError> {
        match IriRef::parse(reference) {
            Ok(valid) if !reference.is_empty() && reference.is_ascii() => Ok(Self(valid.into())),
            _ => Err(LocationError(reference.into())),
        }
    }

    /// The reference as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The reference.
    #[must_use]
    pub const fn reference(&self) -> &IriRef<String> {
        &self.0
    }
}

impl fmt::Display for ImportLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
