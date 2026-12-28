//! The stable error and notice codes of the specification, §7.

use std::fmt;

/// A stable error code of the OWL/JSON specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ErrorCode {
    /// The first JSON value is not a header object, or the document is empty.
    E01,
    /// Encoding: a byte order mark outside a string (a reader skips one at the start), invalid UTF-8, an escaped lone surrogate, a carriage return outside a string, or a missing final line feed.
    E02,
    /// `owlJson` names a version the reader does not implement.
    E03,
    /// JSON syntax error, or an object with two members of the same name.
    E04,
    /// A member that is not allowed in its object.
    E05,
    /// An unknown construct, or a construct that is not allowed in its position.
    E06,
    /// The construct key is missing or late.
    E07,
    /// Wrong arguments of a construct.
    E08,
    /// A JSON `null`, `true`, `false` or number.
    E09,
    /// An invalid IRI reference.
    E10,
    /// An undeclared or invalid prefix, or a rebound standard prefix.
    E11,
    /// An invalid language tag, direction or datatype of a literal.
    E12,
    /// A cardinality that is not a string of decimal digits.
    E13,
    /// An invalid anonymous individual label.
    E14,
    /// Line form: a line that is not exactly one axiom object.
    E15,
    /// Pretty form: `axioms` is not the last member, or content follows the document.
    E16,
    /// `version` without `ontology` in the header.
    E17,
    /// A second construct key in one object.
    E18,
    /// An unknown or duplicate `extensions` entry.
    E19,
    /// A `graph` member that the header does not declare, or outside an axiom.
    E20,
    /// An OWL 2 reader reads a document that declares the `graph` extension.
    E21,
    /// Writer: the value cannot be expressed in the target syntax.
    E22,
    /// Canonical writer: labelling the anonymous individuals exceeded a limit.
    E23,
    /// A resource limit was exceeded.
    E24,
    /// A unary data range where the arity is two or more.
    E25,
    /// An invalid import entry or import location.
    E26,
}

impl ErrorCode {
    /// Every code, in the order of the specification.
    pub const ALL: [Self; 26] = [
        Self::E01,
        Self::E02,
        Self::E03,
        Self::E04,
        Self::E05,
        Self::E06,
        Self::E07,
        Self::E08,
        Self::E09,
        Self::E10,
        Self::E11,
        Self::E12,
        Self::E13,
        Self::E14,
        Self::E15,
        Self::E16,
        Self::E17,
        Self::E18,
        Self::E19,
        Self::E20,
        Self::E21,
        Self::E22,
        Self::E23,
        Self::E24,
        Self::E25,
        Self::E26,
    ];

    /// The code as the specification writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::E01 => "E01",
            Self::E02 => "E02",
            Self::E03 => "E03",
            Self::E04 => "E04",
            Self::E05 => "E05",
            Self::E06 => "E06",
            Self::E07 => "E07",
            Self::E08 => "E08",
            Self::E09 => "E09",
            Self::E10 => "E10",
            Self::E11 => "E11",
            Self::E12 => "E12",
            Self::E13 => "E13",
            Self::E14 => "E14",
            Self::E15 => "E15",
            Self::E16 => "E16",
            Self::E17 => "E17",
            Self::E18 => "E18",
            Self::E19 => "E19",
            Self::E20 => "E20",
            Self::E21 => "E21",
            Self::E22 => "E22",
            Self::E23 => "E23",
            Self::E24 => "E24",
            Self::E25 => "E25",
            Self::E26 => "E26",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A stable notice code of the OWL/JSON specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NoticeCode {
    /// Named graphs were flattened into one ontology.
    N01,
    /// Import locations were dropped, because the target syntax cannot hold them.
    N02,
    /// An imported document declares no ontology IRI.
    N03,
    /// A document read from an import IRI declares other IRIs.
    N04,
}

impl NoticeCode {
    /// Every code, in the order of the specification.
    pub const ALL: [Self; 4] = [Self::N01, Self::N02, Self::N03, Self::N04];

    /// The code as the specification writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::N01 => "N01",
            Self::N02 => "N02",
            Self::N03 => "N03",
            Self::N04 => "N04",
        }
    }
}

impl fmt::Display for NoticeCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
