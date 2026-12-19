//! Streaming OWL/JSON codec for the OWL 2 structural specification.
//!
//! [`OwlJsonReader`] pulls a [`Header`] and then one axiom at a time from an
//! asynchronous source, in the line form (JSON Lines) or the pretty form (one
//! JSON text). It holds one line or one axiom object in memory, never the
//! document.
//!
//! The format is defined by the specification in this repository's `spec/`
//! directory. Every rejected input carries the specification's
//! [`ErrorCode`], a [`Position`] and a [`JsonPath`].
//!
//! ```
//! use iri_rfc3987::Iri;
//! use owl_json_codec::{OwlJsonReader, ReadOptions};
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), owl_json_codec::ReadError> {
//! let document = br#"{"owlJson":"1","prefixes":{"":"http://example.org/people#"}}
//! {"SubClassOf":[":Woman",":Person"]}
//! "#;
//! let scope = Iri::known("urn:example:document");
//! let mut reader = OwlJsonReader::new(document.as_slice(), scope, ReadOptions::default());
//! assert_eq!(reader.header().await?.prefixes().declared().count(), 1);
//! let mut axioms = 0;
//! while let Some(_entry) = reader.next_axiom().await? {
//!     axioms += 1;
//! }
//! assert_eq!(axioms, 1);
//! # Ok(())
//! # }
//! ```

mod code;
mod construct;
mod entry;
mod error;
mod form;
mod header;
mod json;
mod limits;
mod notice;
mod parse;
mod path;
mod position;
mod reader;

pub use code::{ErrorCode, NoticeCode};
pub use construct::{Construct, ConstructFamily};
pub use entry::{AxiomEntry, AxiomGraph};
pub use error::{
    ArgumentFault, ConstructFault, DocumentError, EncodingFault, ErrorKind, ExtensionFault,
    ForbiddenValue, GraphFault, HeaderFault, ImportFault, IriFault, JsonFault, LimitKind,
    LineFault, LiteralFault, PrefixFault, PrettyFault, ReadError,
};
pub use form::DocumentForm;
pub use header::{
    Extension, FORMAT_VERSION, Header, ImportEntry, ImportLocation, LocationError,
    PrefixDeclarationError, Prefixes,
};
pub use limits::{Limits, NestingDepth, NestingDepthError};
pub use notice::{FlattenedGraphs, ImportLocations, Notice};
pub use path::{JsonPath, PathSegment};
pub use position::Position;
pub use reader::{GraphHandling, OwlJsonReader, ReadOptions};
