//! The prefixes of one document.

use iri_namespace::{
    ExpansionError, NameSyntax, PrefixBinding, PrefixLabel, PrefixMap, RedeclarationPolicy,
    StandardPrefix,
};
use iri_rfc3987::Iri;
use thiserror::Error;

/// The name syntax of every prefixed name in this crate.
pub(crate) const SYNTAX: NameSyntax = NameSyntax::OwlJson;

/// The prefixes a document declares, and the four standard ones every
/// document has.
#[derive(Clone, Debug)]
pub struct Prefixes {
    // bounded: one entry per declaration, limited by `Limits::prefixes`.
    map: PrefixMap,
    /// The length of the longest IRI.
    longest: usize,
}

/// A prefix that cannot be declared.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PrefixDeclarationError {
    /// The label is neither empty nor a SPARQL 1.0 `PN_PREFIX`.
    #[error("{0:?} is not a prefix label")]
    InvalidLabel(Box<str>),
    /// The label is already bound to another IRI. The standard prefixes are
    /// always bound.
    #[error("prefix {0:?} is already bound to another IRI")]
    Rebound(Box<str>),
}

impl Default for Prefixes {
    fn default() -> Self {
        let map = PrefixMap::with_standard_prefixes(SYNTAX, RedeclarationPolicy::Reject);
        let lengths = map.iter().map(|binding| binding.namespace().as_str().len());
        Self {
            longest: lengths.max().unwrap_or_default(),
            map,
        }
    }
}

impl PartialEq for Prefixes {
    /// Whether both bind the same labels to the same IRIs.
    fn eq(&self, other: &Self) -> bool {
        self.map.len() == other.map.len()
            && self.map.iter().all(|binding| {
                other
                    .map
                    .get(binding.label().as_str())
                    .is_some_and(|found| found.namespace().as_str() == binding.namespace().as_str())
            })
    }
}

impl Eq for Prefixes {}

impl Prefixes {
    /// Bind `label`, written without its colon, to `iri`.
    ///
    /// # Errors
    ///
    /// Returns [`PrefixDeclarationError`] for an invalid label, and for one
    /// that is bound to another IRI.
    pub fn declare(&mut self, label: &str, iri: Iri<String>) -> Result<(), PrefixDeclarationError> {
        let label = PrefixLabel::try_new(label.to_owned())
            .ok()
            .filter(|label| SYNTAX.accepts_prefix(label))
            .ok_or_else(|| PrefixDeclarationError::InvalidLabel(label.into()))?;
        let name: Box<str> = label.as_str().into();
        let length = iri.as_str().len();
        self.map
            .declare(label, iri)
            .map_err(|_| PrefixDeclarationError::Rebound(name))?;
        self.longest = self.longest.max(length);
        Ok(())
    }

    /// The declared prefixes and their IRIs, without the standard ones.
    pub fn declared(&self) -> impl Iterator<Item = (&str, &str)> {
        self.map
            .iter()
            .map(|binding: &PrefixBinding| (binding.label().as_str(), binding.namespace().as_str()))
            .filter(|(label, _)| !Self::is_standard(label))
    }

    /// The table, for expanding and abbreviating IRIs.
    #[must_use]
    pub fn as_map(&self) -> &PrefixMap {
        &self.map
    }

    /// Whether `label` is one of the standard prefixes.
    pub(crate) fn is_standard(label: &str) -> bool {
        StandardPrefix::of(SYNTAX)
            .iter()
            .any(|prefix| prefix.label() == label)
    }

    /// The most bytes that the IRIs of all names in a text of `length` bytes
    /// can have together. A name takes three bytes or more: `":"`.
    pub(crate) fn most_expanded(&self, length: usize) -> usize {
        (length / 3)
            .saturating_mul(self.longest)
            .saturating_add(length)
    }

    /// The bytes of the IRI that `name` stands for, or 0 when its prefix is
    /// unknown.
    pub(crate) fn expanded_len(&self, name: &str) -> usize {
        name.split_once(':')
            .and_then(|(label, local)| Some((self.map.get(label)?, local)))
            .map_or(0, |(binding, local)| {
                binding.namespace().as_str().len() + local.len()
            })
    }

    /// Expand a prefixed name.
    pub(crate) fn expand(&self, name: &str) -> Result<Iri<String>, ExpansionError> {
        self.map.expand_prefixed_name(name, SYNTAX)
    }
}
