//! The two forms of an OWL/JSON document.

/// The form of a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DocumentForm {
    /// JSON Lines: a header line, then one axiom per line.
    Lines,
    /// One JSON text: the header object with the axioms in its last member.
    Pretty,
}

impl DocumentForm {
    /// The extension, without its dot, of a file that holds this form.
    ///
    /// A writer must use it for the files it makes. It says nothing about a
    /// file to read: there the first JSON value decides.
    #[must_use]
    pub const fn file_extension(self) -> &'static str {
        match self {
            Self::Lines => "owjl",
            Self::Pretty => "owj",
        }
    }

    /// The media type of this form.
    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Lines => "application/owl+jsonl",
            Self::Pretty => "application/owl+json",
        }
    }

    /// The form a media type names, ignoring case and parameters.
    #[must_use]
    pub fn from_media_type(media_type: &str) -> Option<Self> {
        let essence = media_type.split(';').next().unwrap_or_default().trim();
        [Self::Lines, Self::Pretty]
            .into_iter()
            .find(|form| form.media_type().eq_ignore_ascii_case(essence))
    }
}
