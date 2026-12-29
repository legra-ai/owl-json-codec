//! Literals with the datatype `rdf:PlainLiteral`: read as the literal that they
//! stand for, and never written.

mod support;

use iri_rfc3987::Iri;
use owl_json_codec::DocumentForm;
use owl_structural_model::{Axiom, Individual, OwlLiteral};
use rdf_structural_model::RDF_PLAIN_LITERAL;
use sort_governor::SortSpec;
use support::{Document, canonical::Sorter, read, write};

/// Each text with the items of the literal that it stands for.
// bounded: one row for each kind of text.
const FORMS: [(&str, &str); 9] = [
    ("tea@en", r#""tea","@en""#),
    ("a@b@en", r#""a@b","@en""#),
    ("pl@fr", r#""pl","@fr""#),
    ("jane@home", r#""jane","@home""#),
    ("@en", r#""","@en""#),
    ("tea@", r#""tea""#),
    ("tea", r#""tea""#),
    ("", r#""""#),
    ("jane.doe@example.com", r#""jane.doe@example.com""#),
];

/// `document` as lines, as one JSON text, and in the canonical form.
async fn written(document: &Document) -> [String; 3] {
    let canonical = Sorter::new()
        .canonical(document, SortSpec::new(4, 1_000))
        .await;
    [
        write(document, DocumentForm::Lines).await.unwrap(),
        write(document, DocumentForm::Pretty).await.unwrap(),
        canonical.unwrap(),
    ]
}

fn document(items: &str) -> String {
    format!(
        "{{\"owlJson\":\"1\"}}\n{{\"DataPropertyAssertion\":[\"<urn:p>\",\"<urn:i>\",\
         {{\"Literal\":[{items}]}}]}}\n"
    )
}

#[tokio::test]
async fn each_form_is_the_literal_that_it_stands_for() {
    for (lexical, short) in FORMS {
        let expected = read(&document(short)).await.unwrap();
        for datatype in [&format!("<{RDF_PLAIN_LITERAL}>"), "rdf:PlainLiteral"] {
            let source = document(&format!("\"{lexical}\",\"{datatype}\""));
            let found = read(&source).await.unwrap();
            assert_eq!(found, expected, "{source}");
            for written in written(&found).await {
                assert!(!written.contains("PlainLiteral"), "{written}");
                assert_eq!(read(&written).await.unwrap(), found, "{written}");
            }
        }
    }
}

/// A program can still make a literal with the datatype.
#[tokio::test]
async fn a_literal_with_the_datatype_is_written_as_what_it_stands_for() {
    for (lexical, short) in FORMS {
        let expected = read(&document(short)).await.unwrap();
        let mut made = read(&document(short)).await.unwrap();
        let datatype = Iri::known(RDF_PLAIN_LITERAL);
        let axiom = Axiom::data_property_assertion(
            Iri::known("urn:p"),
            Individual::named(Iri::known("urn:i")),
            OwlLiteral::typed(lexical, datatype).unwrap(),
        );
        made.entries = vec![axiom.into()];
        for written in written(&made).await {
            assert!(!written.contains("PlainLiteral"), "{written}");
            assert_eq!(read(&written).await.unwrap(), expected, "{written}");
        }
    }
}

#[tokio::test]
async fn an_invalid_value_of_another_datatype_stays_as_it_is() {
    let source = document("\"tea\",\"xsd:integer\"");
    let found = read(&source).await.unwrap();
    for written in written(&found).await {
        assert!(written.contains("integer"), "{written}");
        assert_eq!(read(&written).await.unwrap(), found);
    }
}

#[tokio::test]
async fn the_datatype_itself_stays() {
    let source =
        "{\"owlJson\":\"1\"}\n{\"DataPropertyRange\":[\"<urn:p>\",\"rdf:PlainLiteral\"]}\n";
    let found = read(source).await.unwrap();
    for written in written(&found).await {
        assert!(written.contains("PlainLiteral"), "{written}");
    }
}
