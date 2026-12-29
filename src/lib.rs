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
//!
//! [`OwlJsonWriter`] writes both forms, one axiom at a time.
//! [`CanonicalWriter`] writes the canonical form, which is the same for every
//! order and spelling of an ontology; it sorts through [`sort_governor`], on
//! disk when the axioms do not fit in memory.
//!
//! ```
//! use owl_json_codec::{DocumentForm, Header, OwlJsonWriter};
//! use owl_structural_model::{Axiom, ClassExpression};
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), owl_json_codec::WriteError> {
//! let mut writer = OwlJsonWriter::new(Vec::new(), DocumentForm::Lines);
//! writer.write_header(&Header::default()).await?;
//! let axiom = Axiom::sub_class_of(ClassExpression::nothing(), ClassExpression::thing());
//! writer.write_axiom(&axiom).await?;
//! let document = writer.finish().await?;
//! assert_eq!(
//!     document,
//!     b"{\"owlJson\":\"1\"}\n{\"SubClassOf\":[\"owl:Nothing\",\"owl:Thing\"]}\n"
//! );
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod canonical;
mod code;
mod construct;
mod entry;
mod error;
mod form;
#[cfg(feature = "format")]
mod format;
mod header;
mod json;
mod label;
mod limits;
mod notice;
mod parse;
mod path;
mod position;
mod reader;
mod render;
mod writer;

pub use canonical::{CanonicalLimits, CanonicalWriter, LabellingLimit};
pub use code::{ErrorCode, NoticeCode};
pub use construct::{Construct, ConstructFamily};
pub use entry::{AxiomEntry, AxiomGraph};
pub use error::{
    ArgumentFault, ConstructFault, DocumentError, EncodingFault, ErrorKind, ExtensionFault,
    ForbiddenValue, GraphFault, HeaderFault, ImportFault, IriFault, JsonFault, LimitKind,
    LineFault, LiteralFault, PrefixFault, PrettyFault, ReadError, WriteError,
};
pub use form::DocumentForm;
#[cfg(feature = "format")]
pub use format::{OwlJsonFormat, PlacedError};
pub use header::{
    Extension, FORMAT_VERSION, Header, ImportEntry, ImportLocation, LocationError,
    PrefixDeclarationError, Prefixes,
};
pub use limits::{Limits, NestingDepth, NestingDepthError};
pub use memory_budget::reader::{MemoryBudget, MemoryBudgetError};
pub use notice::{FlattenedGraphs, ImportLocations, Notice};
pub use path::{JsonPath, PathSegment};
pub use position::Position;
pub use rdf_structural_model::DocumentPosition;
pub use reader::{GraphHandling, OwlJsonReader, ReadOptions};
pub use writer::OwlJsonWriter;

pub(crate) use label::is_anonymous_label;
