//! The codec as a format for a program that takes any.
#![cfg(feature = "format")]

mod unreliable;

use std::{future::poll_fn, num::NonZeroU64, pin::Pin, sync::Arc};

use futures_core::Stream;
use iri_rfc3987::Iri;
use owl_json_codec::{ErrorCode, OwlJsonFormat, PlacedError};
use owl_structural_model::{
    AxiomKind, DocumentItem, DocumentLocation, DocumentSyntax, EntityKind, FormatError,
    FormatErrorKind, FormatInput, NoDeclarations, OntologyFormat, OpenedDocument, Passes,
};
use unreliable::Unreliable;

const SYNTAX: DocumentSyntax = DocumentSyntax::OwlJson;

const SHOP: &str = r#"{"owlJson":"1","prefixes":{"":"https://example.com/"},"ontology":"<https://example.com/shop>","imports":["<https://example.com/sales>"],"annotations":[{"Annotation":[":note",{"Literal":["Shop"]}]}]}
{"Class":":Customer"}
{"SubClassOf":[":Customer","owl:Thing"]}
"#;

fn iri(value: &str) -> Iri<String> {
    Iri::parse(value).expect("an IRI").into()
}

fn shop() -> DocumentLocation {
    DocumentLocation::new(iri("file:///shop"))
}

fn input<'a>(text: &str, location: &'a DocumentLocation) -> FormatInput<'a, Arc<[u8]>> {
    FormatInput::new(text.as_bytes().into(), location, SYNTAX)
}

async fn items<S>(document: OpenedDocument<S>) -> Vec<Result<DocumentItem, FormatError>>
where
    S: Stream<Item = Result<DocumentItem, FormatError>> + Unpin,
{
    let (_, mut stream, passed_over) = document.split();
    assert!(passed_over.is_nothing());
    let mut items = Vec::new();
    while let Some(item) = poll_fn(|context| Pin::new(&mut stream).poll_next(context)).await {
        items.push(item);
    }
    items
}

#[tokio::test]
async fn an_import_keeps_the_locations_that_the_document_states() {
    let stated =
        r#"["<https://example.com/sales>","copies/sales.owjl","https://example.org/sales.owjl"]"#;
    let text = SHOP.replace(r#""<https://example.com/sales>""#, stated);
    let location = shop();
    let opened = OwlJsonFormat
        .open(input(&text, &location), NoDeclarations)
        .await
        .unwrap();
    let import = opened.header().imports().next().unwrap();
    assert_eq!(import.iri().as_str(), "https://example.com/sales");
    let locations: Vec<_> = import.stated_locations().map(|it| it.as_str()).collect();
    assert_eq!(
        locations,
        ["copies/sales.owjl", "https://example.org/sales.owjl"]
    );
}

#[tokio::test]
async fn a_document_opens_with_its_header_and_its_items() {
    let location = shop();
    assert!(OwlJsonFormat.reads(SYNTAX));
    assert!(!OwlJsonFormat.reads(DocumentSyntax::JsonLd));
    assert_eq!(OwlJsonFormat.passes(SYNTAX), Passes::One);
    let opened = OwlJsonFormat
        .open(input(SHOP, &location), NoDeclarations)
        .await
        .unwrap();
    let name = opened.header().id().ontology_iri().unwrap();
    assert_eq!(name.as_str(), "https://example.com/shop");
    let imports: Vec<_> = opened
        .header()
        .imports()
        .map(|it| it.iri().as_str())
        .collect();
    assert_eq!(imports, ["https://example.com/sales"]);

    let items = items(opened).await;
    assert!(matches!(items[0], Ok(DocumentItem::OntologyAnnotation(_))));
    let kinds: Vec<_> = items[1..]
        .iter()
        .map(|item| match item {
            Ok(DocumentItem::Axiom(axiom)) => axiom.kind(),
            other => panic!("unexpected: {other:?}"),
        })
        .collect();
    assert_eq!(kinds, [AxiomKind::Declaration, AxiomKind::SubClassOf]);
}

#[tokio::test]
async fn the_summary_has_the_declared_class() {
    let location = shop();
    let summary = OwlJsonFormat
        .summarize(input(SHOP, &location))
        .await
        .unwrap();
    let customer = iri("https://example.com/Customer");
    assert!(
        summary
            .declarations()
            .kinds_of(&customer)
            .contains(EntityKind::Class)
    );
}

/// The line is said once, by the format, and the codec's error is still there.
#[tokio::test]
async fn an_error_has_its_line_its_code_and_its_path() {
    let location = shop();
    let broken = SHOP.replace("SubClassOf", "SubClasOf");
    let opened = OwlJsonFormat
        .open(input(&broken, &location), NoDeclarations)
        .await
        .unwrap();
    let items = items(opened).await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.kind(), FormatErrorKind::Decode);
    assert_eq!(error.position().map(|at| at.line()), NonZeroU64::new(3));
    let text = error.to_string();
    assert!(text.starts_with("line 3: E06, $: "), "{text}");
    let cause: &PlacedError = error.cause().unwrap().downcast_ref().unwrap();
    assert_eq!(cause.document().code(), ErrorCode::E06);
}

#[tokio::test]
async fn an_error_in_the_pretty_form_has_its_line_too() {
    let location = shop();
    let broken = "{\n\"owlJson\": \"1\",\n\"axioms\": [\n{\"Class\": \"owl:Thing\"},\n{\"Clas\": \"owl:Thing\"}]}";
    let opened = OwlJsonFormat
        .open(input(broken, &location), NoDeclarations)
        .await
        .unwrap();
    let items = items(opened).await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert!(
        error.to_string().starts_with("line 5: E06, $.axioms[1]: "),
        "{error}"
    );
}

/// An error in the header comes before the document is open.
#[tokio::test]
async fn a_broken_header_is_an_error_of_open() {
    let location = shop();
    let broken = SHOP.replace("\"1\"", "\"9\"");
    let error = OwlJsonFormat
        .open(input(&broken, &location), NoDeclarations)
        .await
        .unwrap_err();
    assert_eq!(error.position().map(|at| at.line()), NonZeroU64::new(1));
}

/// A valid document that is larger than the reader takes is not a broken one.
#[tokio::test]
async fn nesting_beyond_the_limit_is_an_error_of_that_kind() {
    let location = shop();
    let deep = format!(
        "{}\":Customer\"{}",
        "{\"ObjectComplementOf\":".repeat(5000),
        "}".repeat(5000)
    );
    let text = format!("{SHOP}{{\"SubClassOf\":[\":Customer\",{deep}]}}\n");
    let opened = OwlJsonFormat
        .open(input(&text, &location), NoDeclarations)
        .await
        .unwrap();
    let items = items(opened).await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.kind(), FormatErrorKind::Limit, "{error}");
}

/// A document can be read on another task than the one that opened it.
#[tokio::test]
async fn a_document_can_be_read_on_another_task() {
    let task = tokio::spawn(async {
        let location = shop();
        let opened = OwlJsonFormat
            .open(input(SHOP, &location), NoDeclarations)
            .await
            .unwrap();
        items(opened).await.len()
    });
    assert_eq!(task.await.unwrap(), 3);
}

/// Named graphs are refused in the header, so none is left out.
#[tokio::test]
async fn named_graphs_are_an_error() {
    let location = shop();
    let text = include_str!("../../examples/graph-extension.owjl");
    let error = OwlJsonFormat
        .open(input(text, &location), NoDeclarations)
        .await
        .unwrap_err();
    assert!(error.to_string().starts_with("line 1: E21"), "{error}");
}

/// A connection that breaks after the header is not the fault of the document.
#[tokio::test]
async fn a_source_that_fails_halfway_is_not_a_broken_document() {
    let location = shop();
    let source = Unreliable {
        text: SHOP.to_owned(),
        whole: 0,
    };
    let opened = OwlJsonFormat
        .open(FormatInput::new(source, &location, SYNTAX), NoDeclarations)
        .await
        .unwrap();
    let items = items(opened).await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.kind(), FormatErrorKind::Source, "{error}");
}
