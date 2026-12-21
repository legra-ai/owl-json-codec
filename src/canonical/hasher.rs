//! Digests of lists of strings.

use sha2::{Digest as _, Sha256};

use crate::render::Digest;

/// Hashes strings, each followed by a line feed.
#[derive(Clone, Default)]
pub(super) struct ListHasher(Sha256);

impl ListHasher {
    pub(super) fn push(&mut self, text: &str) {
        self.0.update(text);
        self.0.update(b"\n");
    }

    /// The digest of `texts` in sorted order.
    pub(super) fn sorted(mut texts: Vec<&str>) -> Digest {
        texts.sort_unstable();
        let mut hasher = Self::default();
        for text in texts {
            hasher.push(text);
        }
        hasher.finish()
    }

    pub(super) fn finish(self) -> Digest {
        <[u8; 32]>::from(self.0.finalize()).into()
    }
}
