//! Annotations.

use owl_structural_model::{
    Annotation, AnnotationSubject, AnnotationValue, AxiomAnnotations, Individual,
};

use super::{Parser, arguments::Arguments, parser::ANNOTATIONS};
use crate::{
    ArgumentFault, Construct, GraphFault, JsonFault,
    json::{Fault, Parsed, ValueKind, WithinPath},
    parse::parser::GRAPH,
};

impl Parser<'_> {
    /// Read the non-empty array of an `annotations` member.
    pub(super) fn annotations(&mut self) -> Parsed<Vec<Annotation>> {
        let mut items = Arguments::open_nested(self)?;
        let annotations = items.rest(self, 0, Self::annotation)?;
        if annotations.is_empty() {
            return Err(items.fault(self, ArgumentFault::EmptyArray));
        }
        Ok(annotations)
    }

    fn annotation(&mut self) -> Parsed<Annotation> {
        let construct = self.open_construct(|construct| construct == Construct::Annotation)?;
        let mut arguments = Arguments::open(self, construct)?;
        let property = arguments.required(self, Self::iri)?;
        let value = arguments.required(self, Self::annotation_value)?;
        arguments.close(self)?;
        let annotation = Annotation::new(property, value);
        let Some(member) = self.cursor.next_member(false)? else {
            return Ok(annotation);
        };
        match &*member.name {
            ANNOTATIONS => self.cursor.colon()?,
            GRAPH => return Err(Fault::new(member.at, GraphFault::NotAnAxiom)),
            name => {
                let kind = Self::unexpected_member(construct, name);
                return Err(Fault::new(member.at, kind));
            }
        }
        let nested = self.annotations().at_member(ANNOTATIONS)?;
        if let Some(member) = self.cursor.next_member(false)? {
            let kind = match &*member.name {
                ANNOTATIONS => JsonFault::DuplicateMember(ANNOTATIONS.into()).into(),
                GRAPH => GraphFault::NotAnAxiom.into(),
                name => Self::unexpected_member(construct, name),
            };
            return Err(Fault::new(member.at, kind));
        }
        Ok(annotation.with_annotations(AxiomAnnotations::new(nested)))
    }

    pub(super) fn annotation_value(&mut self) -> Parsed<AnnotationValue> {
        if self.cursor.value_kind()? == ValueKind::Object {
            return self.literal().map(AnnotationValue::Literal);
        }
        Ok(match self.individual()? {
            Individual::Named(iri) => AnnotationValue::Iri(iri),
            Individual::Anonymous(label) => AnnotationValue::AnonymousIndividual(label),
        })
    }

    pub(super) fn annotation_subject(&mut self) -> Parsed<AnnotationSubject> {
        Ok(match self.individual()? {
            Individual::Named(iri) => AnnotationSubject::Iri(iri),
            Individual::Anonymous(label) => AnnotationSubject::AnonymousIndividual(label),
        })
    }
}
