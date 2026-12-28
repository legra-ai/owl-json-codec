//! The detail of each error kind.

use owl_structural_model::StructuralModelError;
use thiserror::Error;

use crate::{Construct, LocationError, NestingDepth};

/// `E01`: the document does not start with a header object.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum HeaderFault {
    /// The document has no content.
    #[error("the document is empty")]
    EmptyDocument,
    /// The first JSON value is not an object.
    #[error("the first JSON value is not an object")]
    NotAnObject,
    /// The first object has no `owlJson` member, or has it after `axioms`.
    #[error("the first object has no owlJson member")]
    MissingVersion,
}

/// `E02`: the bytes are not the encoding the format requires.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum EncodingFault {
    /// U+FEFF outside a string, other than one at the start of the document,
    /// which a reader skips.
    #[error("byte order mark")]
    ByteOrderMark,
    /// The bytes are not UTF-8.
    #[error("invalid UTF-8")]
    InvalidUtf8,
    /// A `\u` escape of half a surrogate pair.
    #[error("escaped lone surrogate")]
    LoneSurrogate,
    /// U+000D outside a string.
    #[error("carriage return outside a string")]
    CarriageReturn,
    /// The last line of the line form does not end with a line feed.
    #[error("the last line has no final line feed")]
    MissingFinalLineFeed,
}

/// `E04`: the text is not JSON, or repeats a member name.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum JsonFault {
    /// A byte that cannot occur here.
    #[error("unexpected character")]
    UnexpectedCharacter,
    /// The text ends inside a JSON value.
    #[error("unexpected end of JSON text")]
    UnexpectedEnd,
    /// An unescaped control character in a string.
    #[error("unescaped control character in a string")]
    ControlCharacter,
    /// An escape sequence JSON does not have.
    #[error("invalid escape sequence")]
    InvalidEscape,
    /// Two members of one object have the same name.
    #[error("duplicate member {0:?}")]
    DuplicateMember(Box<str>),
}

/// `E06`: a construct that is unknown or in the wrong place.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ConstructFault {
    /// The first member is not a construct name.
    #[error("unknown construct {0:?}")]
    Unknown(Box<str>),
    /// The construct exists but is not allowed in this position.
    #[error("{0} is not allowed here")]
    Misplaced(Construct),
    /// A string where only an object is allowed.
    #[error("a string is not allowed here, only an object")]
    MisplacedString,
}

/// `E08`: the arguments do not fit the construct.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ArgumentFault {
    /// Fewer arguments than required.
    #[error("too few arguments, at least {minimum} required")]
    TooFew {
        /// The least number of arguments.
        minimum: usize,
    },
    /// More arguments than allowed.
    #[error("too many arguments, at most {maximum} allowed")]
    TooMany {
        /// The greatest number of arguments.
        maximum: usize,
    },
    /// An array where a single value belongs.
    #[error("an array is not allowed here")]
    UnexpectedArray,
    /// A single value where an array belongs.
    #[error("an array is required here")]
    ExpectedArray,
    /// A header member that must be an object is not one.
    #[error("an object is required here")]
    ExpectedObject,
    /// An empty array where an absent member means "none".
    #[error("an empty array is not allowed here")]
    EmptyArray,
    /// A facet that no value follows.
    #[error("a facet has no value")]
    FacetWithoutValue,
    /// Facets and values that do not alternate.
    #[error("facets and values must alternate")]
    FacetOrder,
    /// `HasKey` with two empty lists.
    #[error("a key needs at least one property")]
    EmptyKey,
    /// The structural model rejects the arguments.
    #[error(transparent)]
    Structure(#[from] StructuralModelError),
}

/// `E09`: a JSON value that occurs nowhere in the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ForbiddenValue {
    /// `null`.
    #[error("null")]
    Null,
    /// `true` or `false`.
    #[error("a boolean")]
    Boolean,
    /// A number.
    #[error("a number")]
    Number,
}

/// `E10`: a string that is not an IRI reference.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum IriFault {
    /// Neither `<IRI>` nor a prefixed name.
    #[error("{0:?} is neither <IRI> nor a prefixed name")]
    NotAReference(Box<str>),
    /// The IRI is malformed or not absolute.
    #[error("{0:?} is not an absolute IRI")]
    NotAbsolute(Box<str>),
}

/// `E11`: a prefix that cannot be used or declared.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PrefixFault {
    /// The prefix of a name is not declared.
    #[error("prefix {0:?} is not declared")]
    Undeclared(Box<str>),
    /// The label is neither empty nor a `PN_PREFIX`.
    #[error("{0:?} is not a prefix label")]
    InvalidLabel(Box<str>),
    /// A standard prefix is bound to another IRI.
    #[error("standard prefix {0:?} has a fixed IRI")]
    StandardRebound(Box<str>),
}

/// `E12`: an invalid combination of literal items.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LiteralFault {
    /// The language tag is empty or not a BCP 47 tag.
    #[error("{0:?} is not a language tag")]
    LanguageTag(Box<str>),
    /// A direction that does not follow a language tag.
    #[error("a base direction needs a language tag")]
    DirectionWithoutLanguage,
    /// A direction other than `ltr` and `rtl`.
    #[error("{0:?} is not a base direction")]
    Direction(Box<str>),
    /// `rdf:langString` or `rdf:dirLangString` written as a datatype.
    #[error("datatype <{0}> needs a language tag and is never written")]
    ImpliedDatatype(Box<str>),
}

/// `E15`: a line of the line form that is not one axiom object.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LineFault {
    /// The line is empty or only whitespace.
    #[error("empty line")]
    Empty,
    /// A second header.
    #[error("second header line")]
    SecondHeader,
    /// Another JSON value follows on the same line.
    #[error("more than one JSON value on a line")]
    SecondValue,
    /// The line holds a JSON value that is not an object.
    #[error("the line is not a JSON object")]
    NotAnObject,
    /// The header spans more than one line.
    #[error("the header of the line form spans several lines")]
    HeaderSpansLines,
    /// The header has an `axioms` member, so this is the pretty form.
    #[error("the header line has an axioms member, as in the pretty form")]
    HeaderWithAxioms,
}

/// `E16`: the end of a pretty document is wrong.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PrettyFault {
    /// Another member follows `axioms`.
    #[error("axioms is not the last member")]
    AxiomsNotLast,
    /// Content follows the closing brace.
    #[error("content after the end of the document")]
    TrailingContent,
    /// The document has no `axioms` member, so this is the line form.
    #[error("the document has no axioms member, as in the line form")]
    MissingAxioms,
}

/// `E19`: an invalid `extensions` entry.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ExtensionFault {
    /// The extension is not known.
    #[error("unknown extension {0:?}")]
    Unknown(Box<str>),
    /// The extension is listed twice.
    #[error("duplicate extension {0:?}")]
    Duplicate(Box<str>),
}

/// `E20`: a `graph` member where none is allowed.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum GraphFault {
    /// The header does not declare the extension.
    #[error("graph member, but the header does not declare the graph extension")]
    Undeclared,
    /// The object is not an axiom.
    #[error("graph member outside an axiom")]
    NotAnAxiom,
}

/// `E24`: the limit that was exceeded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum LimitKind {
    /// Bytes of one line, header or axiom.
    #[error("line length limit of {limit} bytes exceeded")]
    LineBytes {
        /// The configured limit.
        limit: usize,
    },
    /// Nested arrays and objects.
    #[error("nesting depth limit of {limit} exceeded", limit = limit.get())]
    NestingDepth {
        /// The configured limit.
        limit: NestingDepth,
    },
    /// Elements of one array.
    #[error("limit of {limit} operands exceeded")]
    Operands {
        /// The configured limit.
        limit: usize,
    },
    /// Declared prefixes.
    #[error("limit of {limit} prefixes exceeded")]
    Prefixes {
        /// The configured limit.
        limit: usize,
    },
    /// Bytes that the prefixed names of one header or axiom stand for.
    #[error("limit of {limit} bytes of expanded names exceeded")]
    ExpandedBytes {
        /// The configured limit.
        limit: usize,
    },
    /// Distinct graphs counted while flattening.
    #[error("limit of {limit} graphs exceeded")]
    Graphs {
        /// The configured limit.
        limit: usize,
    },
    /// Bytes of the names of these graphs.
    #[error("limit of {limit} bytes of graph names exceeded")]
    GraphBytes {
        /// The configured limit.
        limit: usize,
    },
}

/// `E26`: an invalid import entry.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ImportFault {
    /// The entry array has no import IRI.
    #[error("empty import entry")]
    Empty,
    /// The entry array has an import IRI and no location.
    #[error("import entry without a location; write the IRI as a plain string")]
    NoLocation,
    /// The entry or a location is not a string.
    #[error("an import location must be a string")]
    NotAString,
    /// The location is not a URL reference.
    #[error(transparent)]
    Location(#[from] LocationError),
}
