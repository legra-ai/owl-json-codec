//! The renderer's state, names and literals.

use iri_namespace::PrefixMap;
use iri_rfc3987::Iri;
use owl_structural_model::{
    Annotation, AnnotationSubject, AnnotationValue, BlankNodeId, Cardinality, Individual,
    ObjectPropertyExpression, OwlLiteral,
};
use rdf_structural_model::{LanguageTag, LiteralFacets};

use super::{Collected, Found, text::push_string};
use crate::{Construct, WriteError, header::SYNTAX, is_anonymous_label};

/// The datatype that is never written, because it is the default.
const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
/// The OWL 2 datatype whose lexical forms hold a language tag.
const PLAIN_LITERAL: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#PlainLiteral";

/// The result of rendering: nothing, or why the value has no OWL/JSON form.
pub(crate) type Rendered = Result<(), WriteError>;

/// Appends compact JSON to a string.
pub(crate) struct Renderer<'r> {
    pub(super) out: &'r mut String,
    /// The prefixes to shorten IRIs with. `None` selects the canonical form.
    prefixes: Option<&'r PrefixMap>,
    /// Whether the addresses of ontologies are never shortened.
    full_addresses: bool,
    /// The labels and their sets. Only the canonical form collects them.
    pub(super) collected: Collected,
    /// The one scope of all anonymous individuals in the document.
    scope: &'r mut Option<Iri<String>>,
}

impl<'r> Renderer<'r> {
    /// A renderer that keeps order, labels and prefixes.
    pub(crate) fn plain(
        out: &'r mut String,
        prefixes: &'r PrefixMap,
        scope: &'r mut Option<Iri<String>>,
    ) -> Self {
        Self {
            out,
            prefixes: Some(prefixes),
            full_addresses: false,
            collected: Collected::default(),
            scope,
        }
    }

    /// A renderer of the canonical form.
    pub(crate) fn canonical(out: &'r mut String, scope: &'r mut Option<Iri<String>>) -> Self {
        Self {
            out,
            prefixes: None,
            full_addresses: true,
            collected: Collected::default(),
            scope,
        }
    }

    /// The same renderer, which writes the addresses of the ontology, its
    /// version and its imports in full if `full` says so.
    pub(crate) fn with_full_addresses(mut self, full: bool) -> Self {
        self.full_addresses = full;
        self
    }

    /// The labels that were written, and the sets that they are part of.
    pub(crate) fn into_collected(self) -> Collected {
        self.collected
    }

    pub(super) fn is_canonical(&self) -> bool {
        self.prefixes.is_none()
    }

    /// Open the object of a construct and write its key.
    pub(super) fn open(&mut self, construct: Construct) {
        self.out.push_str("{\"");
        self.out.push_str(construct.name());
        self.out.push_str("\":");
    }

    /// Open the object of a construct and its argument array.
    pub(super) fn open_array(&mut self, construct: Construct) {
        self.open(construct);
        self.out.push('[');
    }

    pub(super) fn comma(&mut self) {
        self.out.push(',');
    }

    /// Write `items` separated by commas.
    pub(super) fn list<T>(
        &mut self,
        items: &[T],
        mut write: impl FnMut(&mut Self, &T) -> Rendered,
    ) -> Rendered {
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                self.comma();
            }
            write(self, item)?;
        }
        Ok(())
    }

    /// Write an IRI reference. An IRI has no character that JSON escapes.
    pub(super) fn iri(&mut self, iri: &Iri<String>) {
        let Some(prefixes) = self.prefixes else {
            return self.full_iri(iri);
        };
        self.out.push('"');
        prefixes
            .abbreviate_str(iri.as_str(), SYNTAX)
            .write_to(SYNTAX, self.out)
            .expect("a String accepts all text");
        self.out.push('"');
    }

    /// Write the address of an ontology: an IRI that names no entity.
    pub(super) fn address(&mut self, iri: &Iri<String>) {
        if self.full_addresses {
            self.full_iri(iri);
        } else {
            self.iri(iri);
        }
    }

    fn full_iri(&mut self, iri: &Iri<String>) {
        self.out.push_str("\"<");
        self.out.push_str(iri.as_str());
        self.out.push_str(">\"");
    }

    pub(super) fn string(&mut self, text: &str) {
        push_string(self.out, text);
    }

    pub(super) fn cardinality(&mut self, cardinality: &Cardinality) {
        self.out.push('"');
        self.out.push_str(cardinality.as_str());
        self.out.push('"');
    }

    pub(super) fn object_property(&mut self, property: &ObjectPropertyExpression) -> Rendered {
        match property {
            ObjectPropertyExpression::Named(iri) => self.iri(iri),
            ObjectPropertyExpression::InverseOf(iri) => {
                self.open(Construct::ObjectInverseOf);
                self.iri(iri);
                self.out.push('}');
            }
        }
        Ok(())
    }

    pub(super) fn individual(&mut self, individual: &Individual) -> Rendered {
        match individual {
            Individual::Named(iri) => {
                self.iri(iri);
                Ok(())
            }
            Individual::Anonymous(node) => self.anonymous(node),
        }
    }

    fn anonymous(&mut self, node: &BlankNodeId) -> Rendered {
        match self.scope {
            Some(scope) if scope == node.scope() => {}
            None => *self.scope = Some(node.scope().clone()),
            Some(_) => return Err(WriteError::SeveralScopes(node.label().into())),
        }
        let label = node.label();
        if !is_anonymous_label(label) {
            return Err(WriteError::AnonymousLabel(label.into()));
        }
        self.out.push_str("\"_:");
        if self.is_canonical() {
            self.collected.found.push(Found {
                label: label.to_owned(),
                at: self.out.len(),
            });
        }
        self.out.push_str(label);
        self.out.push('"');
        Ok(())
    }

    pub(super) fn literal(&mut self, literal: &OwlLiteral) {
        self.open_array(Construct::Literal);
        let datatype = literal.metadata().datatype();
        match literal.metadata().facets() {
            LiteralFacets::None if datatype.as_str() == XSD_STRING => {
                self.string(literal.lexical());
            }
            LiteralFacets::None => {
                if !self.is_canonical() || !self.plain_literal(literal) {
                    self.string(literal.lexical());
                    self.comma();
                    self.iri(datatype);
                }
            }
            LiteralFacets::Language(language) => {
                self.string(literal.lexical());
                self.language(language.as_str());
            }
            LiteralFacets::Directional {
                language,
                direction,
            } => {
                self.string(literal.lexical());
                self.language(language.as_str());
                self.out.push_str(",\"");
                self.out.push_str(direction.as_str());
                self.out.push('"');
            }
        }
        self.out.push_str("]}");
    }

    /// Write an `rdf:PlainLiteral` as its string and language tag. `false`
    /// when the literal is not one, or its lexical form is invalid.
    fn plain_literal(&mut self, literal: &OwlLiteral) -> bool {
        if literal.metadata().datatype().as_str() != PLAIN_LITERAL {
            return false;
        }
        let Some((text, language)) = literal.lexical().rsplit_once('@') else {
            return false;
        };
        if language.is_empty() {
            self.string(text);
            return true;
        }
        if LanguageTag::try_new(language).is_err() {
            return false;
        }
        self.string(text);
        self.language(language);
        true
    }

    fn language(&mut self, tag: &str) {
        self.out.push_str(",\"@");
        if self.is_canonical() {
            self.out
                .extend(tag.chars().map(|character| character.to_ascii_lowercase()));
        } else {
            self.out.push_str(tag);
        }
        self.out.push('"');
    }

    /// Write `,"annotations":[…]`, or nothing when there are none.
    pub(super) fn annotations_member(&mut self, annotations: &[Annotation]) -> Rendered {
        if annotations.is_empty() {
            return Ok(());
        }
        self.out.push_str(",\"annotations\":[");
        self.set(annotations, 1, Self::annotation)?;
        self.out.push(']');
        Ok(())
    }

    pub(super) fn annotation(&mut self, annotation: &Annotation) -> Rendered {
        self.open_array(Construct::Annotation);
        self.iri(annotation.property());
        self.comma();
        self.annotation_value(annotation.value())?;
        self.out.push(']');
        self.annotations_member(annotation.annotations().as_slice())?;
        self.out.push('}');
        Ok(())
    }

    pub(super) fn annotation_value(&mut self, value: &AnnotationValue) -> Rendered {
        match value {
            AnnotationValue::Iri(iri) => self.iri(iri),
            AnnotationValue::AnonymousIndividual(node) => return self.anonymous(node),
            AnnotationValue::Literal(literal) => self.literal(literal),
        }
        Ok(())
    }

    pub(super) fn annotation_subject(&mut self, subject: &AnnotationSubject) -> Rendered {
        match subject {
            AnnotationSubject::Iri(iri) => self.iri(iri),
            AnnotationSubject::AnonymousIndividual(node) => return self.anonymous(node),
        }
        Ok(())
    }
}
