//! The format's optional features.

/// An extension a header can declare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Extension {
    /// `graph`: axioms may name the graph that holds them.
    Graph,
}

impl Extension {
    /// Every extension this crate knows.
    pub const ALL: [Self; 1] = [Self::Graph];

    /// The name as written in the header.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Graph => "graph",
        }
    }

    /// The extension called `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|extension| extension.name() == name)
    }
}
