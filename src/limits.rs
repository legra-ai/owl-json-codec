//! Resource limits of one document.

use std::num::NonZeroUsize;

use thiserror::Error;

/// The resource limits of a reader. Exceeding one is error `E24`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of one line, or in the pretty form of the header or one axiom.
    /// This bounds the memory a reader uses.
    pub line_bytes: NonZeroUsize,
    /// Nested JSON arrays and objects in one line or axiom.
    pub nesting_depth: NestingDepth,
    /// Elements of one JSON array.
    pub operands: NonZeroUsize,
    /// Prefixes a header declares, not counting the standard ones.
    pub prefixes: usize,
    /// Distinct named graphs a flattening reader counts.
    pub graphs: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            line_bytes: const { NonZeroUsize::new(16 << 20).unwrap() },
            nesting_depth: NestingDepth::DEFAULT,
            operands: const { NonZeroUsize::new(1 << 20).unwrap() },
            prefixes: 4096,
            graphs: 1 << 16,
        }
    }
}

/// How deep JSON arrays and objects may nest.
///
/// One class expression takes two levels: its object and its argument array.
/// The depth has a maximum because axioms are recursive values, which are
/// read, compared and dropped on the call stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NestingDepth(u16);

/// A nesting depth that is zero or above [`NestingDepth::MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("nesting depth {0} is not between 1 and {max}", max = NestingDepth::MAX.get())]
pub struct NestingDepthError(usize);

impl NestingDepth {
    /// The default: 128 levels.
    pub const DEFAULT: Self = Self(128);
    /// The greatest depth that can be configured: 256 levels.
    pub const MAX: Self = Self(256);

    /// A depth of `levels`.
    ///
    /// # Errors
    ///
    /// Returns [`NestingDepthError`] for zero and above [`Self::MAX`].
    pub fn try_new(levels: usize) -> Result<Self, NestingDepthError> {
        u16::try_from(levels)
            .ok()
            .filter(|levels| (1..=Self::MAX.0).contains(levels))
            .map(Self)
            .ok_or(NestingDepthError(levels))
    }

    /// The number of levels.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0 as usize
    }
}

impl Default for NestingDepth {
    fn default() -> Self {
        Self::DEFAULT
    }
}
