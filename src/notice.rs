//! Typed notices: facts a caller must know although nothing failed.

use std::fmt;

use iri_rfc3987::Iri;

use crate::{Header, ImportEntry, ImportLocation, NoticeCode};

/// Something a reader or converter did that the caller asked for or must
/// know, with its stable [`NoticeCode`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// `N01`: named graphs were flattened into one ontology.
    GraphsFlattened(FlattenedGraphs),
    /// `N02`: import locations were dropped, because the target syntax cannot
    /// hold them.
    // bounded: at most the imports of one header.
    LocationsDropped(Vec<ImportLocations>),
}

/// The graphs a flattening reader merged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlattenedGraphs {
    pub(crate) named: usize,
    pub(crate) default: bool,
}

impl FlattenedGraphs {
    /// The number of distinct named graphs.
    #[must_use]
    pub fn named(&self) -> usize {
        self.named
    }

    /// Whether the default graph held an axiom.
    #[must_use]
    pub fn includes_default(&self) -> bool {
        self.default
    }

    /// The number of distinct graphs, counting the default graph when it
    /// held an axiom.
    #[must_use]
    pub fn total(&self) -> usize {
        self.named + usize::from(self.default)
    }
}

/// An import IRI and the locations that were dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportLocations {
    iri: Iri<String>,
    // bounded: the locations of one import entry.
    locations: Vec<ImportLocation>,
}

impl ImportLocations {
    /// The import IRI.
    #[must_use]
    pub fn iri(&self) -> &Iri<String> {
        &self.iri
    }

    /// Its locations, in order of preference.
    #[must_use]
    pub fn locations(&self) -> &[ImportLocation] {
        &self.locations
    }
}

impl Notice {
    /// The stable code.
    #[must_use]
    pub fn code(&self) -> NoticeCode {
        match self {
            Self::GraphsFlattened(_) => NoticeCode::N01,
            Self::LocationsDropped(_) => NoticeCode::N02,
        }
    }

    /// The notice a converter must report when it writes `header` in a syntax
    /// that cannot hold import locations, or `None` when there are none.
    #[must_use]
    pub fn locations_dropped(header: &Header) -> Option<Self> {
        // bounded: the import entries of one header.
        let dropped: Vec<ImportLocations> = header
            .imports()
            .iter()
            .filter(|entry| !entry.locations().is_empty())
            .map(ImportEntry::to_dropped)
            .collect();
        (!dropped.is_empty()).then_some(Self::LocationsDropped(dropped))
    }
}

impl ImportEntry {
    fn to_dropped(&self) -> ImportLocations {
        ImportLocations {
            iri: self.iri().clone(),
            locations: self.locations().to_vec(),
        }
    }
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.code())?;
        match self {
            Self::GraphsFlattened(graphs) => {
                write!(f, "{} named graphs flattened", graphs.total())
            }
            Self::LocationsDropped(imports) => {
                f.write_str("import locations dropped:")?;
                for import in imports {
                    write!(f, " <{}>", import.iri.as_str())?;
                    for location in &import.locations {
                        write!(f, " {}", location.as_str())?;
                    }
                }
                Ok(())
            }
        }
    }
}
