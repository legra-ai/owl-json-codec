//! Lines of the canonical form with the labels of the document.

use std::mem::size_of;

use serde::{Deserialize, Serialize};

use super::template::Template;
use crate::render::Collected;

/// The number of the header. Axioms are numbered from 1.
pub(super) const HEADER: u64 = 0;

/// A header or axiom.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Line {
    pub(super) template: Template,
    /// The distinct labels, by their numbers in the template.
    // bounded: the anonymous individuals of one axiom or header.
    pub(super) labels: Vec<String>,
}

impl Line {
    pub(super) fn new(text: &str, collected: Collected) -> Self {
        let (template, labels) = Template::new(text, collected);
        Self { template, labels }
    }

    /// The bytes that the line keeps in memory.
    pub(super) fn retained(&self) -> usize {
        let labels = self.labels.iter();
        let labels: usize = labels.map(|label| size_of::<String>() + label.len()).sum();
        size_of::<Self>() + self.template.retained() + labels
    }
}
