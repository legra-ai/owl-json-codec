//! The W3C Primer read from OWL/JSON equals the Primer read from
//! Functional-Style Syntax.

mod support;

use std::num::NonZeroUsize;

use owl_functional_codec::{Event, FunctionalReader, Limits};
use owl_json_codec::{DocumentForm, Header, ImportEntry, Prefixes, ReadOptions};
use owl_structural_model::Axiom;
use support::{Document, read, read_with, scope, write};

const FUNCTIONAL: &str = include_str!("w3c/primer-section-13.ofn");

/// The Primer as the Functional-Style codec reads it.
async fn functional() -> (Header, Vec<Axiom>) {
    let limits = Limits {
        token_bytes: NonZeroUsize::new(4096).expect("not zero"),
        prefixes: 16,
    };
    let mut reader =
        FunctionalReader::new(FUNCTIONAL.as_bytes(), limits).with_blank_node_scope(scope());
    let mut header = Header::default();
    let mut prefixes = Prefixes::default();
    let mut axioms = Vec::new();
    while let Some(event) = reader.next_event().await.expect("the Primer is valid") {
        header = match event {
            Event::Prefix { name, namespace } => {
                prefixes.declare(&name, namespace).expect("a valid prefix");
                header
            }
            Event::Ontology(id) => header.with_ontology_id(id),
            Event::Import(iri) => header.with_import(ImportEntry::new(iri)),
            Event::OntologyAnnotation(annotation) => header.with_annotation(*annotation),
            Event::Axiom(axiom) => {
                axioms.push(*axiom);
                header
            }
            Event::End => header,
        };
    }
    (header.with_prefixes(prefixes), axioms)
}

#[tokio::test]
async fn both_forms_equal_the_functional_primer() {
    let (header, axioms) = functional().await;
    assert!(axioms.len() > 100, "{}", axioms.len());
    for name in ["primer.owj", "primer.pretty.owj"] {
        let path = format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("example");
        let document = read_with(&bytes, ReadOptions::default())
            .await
            .expect("valid");
        assert_eq!(document.header, header, "{name}");
        let found: Vec<&Axiom> = document.entries.iter().map(|entry| entry.axiom()).collect();
        assert_eq!(found.len(), axioms.len(), "{name}");
        for (found, expected) in found.into_iter().zip(&axioms) {
            assert_eq!(found, expected, "{name}");
        }
    }
}

/// The functional Primer, written as OWL/JSON, reads back as itself and
/// equals the published example.
#[tokio::test]
async fn the_functional_primer_is_written_in_both_forms() {
    let (header, axioms) = functional().await;
    let document = Document {
        header,
        entries: axioms.into_iter().map(Into::into).collect(),
        notices: Vec::new(),
    };
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let text = write(&document, form).await.expect("writable");
        assert_eq!(read(&text).await.expect("valid"), document, "{form:?}");
    }
    let path = format!("{}/examples/primer.owj", env!("CARGO_MANIFEST_DIR"));
    let example = std::fs::read_to_string(path).expect("example");
    let example = read(&example).await.expect("valid");
    let lines = write(&example, DocumentForm::Lines).await;
    let written = write(&document, DocumentForm::Lines).await;
    assert_eq!(written.expect("writable"), lines.expect("writable"));
}
