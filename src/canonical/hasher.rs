//! Digests of lists of strings.

use std::fmt::Display;

use sha2::{Digest as _, Sha256};

use super::token::Digest;

/// Hashes strings, each followed by a line feed.
#[derive(Clone, Default)]
pub(super) struct ListHasher(Sha256);

impl ListHasher {
    pub(super) fn push(&mut self, text: &str) {
        self.0.update(text);
        self.0.update(b"\n");
    }

    /// The digest of one string.
    pub(super) fn text(text: &str) -> Digest {
        let mut hasher = Self::default();
        hasher.push(text);
        hasher.finish()
    }

    /// The digest of `texts`, which are sorted.
    pub(super) fn list(texts: impl IntoIterator<Item = impl Display>) -> Digest {
        let mut hasher = Self::default();
        for text in texts {
            hasher.push(&text.to_string());
        }
        hasher.finish()
    }

    pub(super) fn finish(self) -> Digest {
        <[u8; 32]>::from(self.0.finalize()).into()
    }
}
