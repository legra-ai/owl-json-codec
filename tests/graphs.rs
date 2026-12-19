//! The named-graph extension.

mod support;

use std::num::NonZeroUsize;

use iri_rfc3987::Iri;
use owl_json_codec::{
    AxiomGraph, ErrorCode, Extension, GraphHandling, Limits, Notice, NoticeCode, ReadOptions,
};
use support::{Document, read, read_with};

const GRAPHS: &str = r#"{"owlJson":"1","extensions":["graph"],"prefixes":{"":"http://e/"}}
{"Class":":A","graph":"<urn:g:1>"}
{"Class":":B","graph":"<urn:g:2>","annotations":[{"Annotation":["rdfs:label",{"Literal":["b"]}]}]}
{"Class":":C","graph":"<urn:g:1>"}
{"Class":":D"}
"#;

fn with(graphs: GraphHandling) -> ReadOptions {
    ReadOptions::default().with_graphs(graphs)
}

fn flattened(document: &Document) -> (usize, bool, usize) {
    let [notice] = document.notices.as_slice() else {
        panic!("one notice, not {:?}", document.notices);
    };
    assert_eq!(notice.code(), NoticeCode::N01);
    let Notice::GraphsFlattened(graphs) = notice else {
        panic!("not a flattening notice: {notice}");
    };
    (graphs.named(), graphs.includes_default(), graphs.total())
}

#[tokio::test]
async fn graphs_are_rejected_at_the_header_by_default() {
    let error = read(GRAPHS).await.expect_err("E21");
    assert_eq!(error.code(), Some(ErrorCode::E21));
    let position = error.document().expect("document error").position();
    assert_eq!(position.line().map(u64::from), Some(1));
}

#[tokio::test]
async fn a_graph_aware_reader_keeps_every_graph() {
    let document = read_with(GRAPHS.as_bytes(), with(GraphHandling::Preserve))
        .await
        .expect("valid");
    assert!(document.header.declares(Extension::Graph));
    let graphs: Vec<&AxiomGraph> = document.entries.iter().map(|entry| entry.graph()).collect();
    let named = |iri| AxiomGraph::Named(Iri::known(iri));
    assert_eq!(
        graphs,
        [
            &named("urn:g:1"),
            &named("urn:g:2"),
            &named("urn:g:1"),
            &AxiomGraph::Default
        ]
    );
    assert_eq!(
        document.entries[1].axiom().annotations().as_slice().len(),
        1
    );
    assert!(document.notices.is_empty());
}

#[tokio::test]
async fn flattening_drops_the_graphs_and_says_so() {
    let document = read_with(GRAPHS.as_bytes(), with(GraphHandling::Flatten))
        .await
        .expect("valid");
    assert!(
        document
            .entries
            .iter()
            .all(|entry| *entry.graph() == AxiomGraph::Default)
    );
    assert_eq!(document.entries.len(), 4);
    assert_eq!(flattened(&document), (2, true, 3));
}

#[tokio::test]
async fn flattening_a_document_without_graph_members_still_says_so() {
    let text = "{\"owlJson\":\"1\",\"extensions\":[\"graph\"]}\n{\"Class\":\"owl:Thing\"}\n";
    let document = read_with(text.as_bytes(), with(GraphHandling::Flatten))
        .await
        .expect("valid");
    assert_eq!(flattened(&document), (0, true, 1));
    let plain = read_with(b"{\"owlJson\":\"1\"}\n", with(GraphHandling::Flatten))
        .await
        .expect("valid");
    assert!(plain.notices.is_empty(), "nothing was flattened");
}

#[tokio::test]
async fn an_undeclared_graph_is_an_error_for_every_reader() {
    let text = "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\",\"graph\":\"<urn:g:1>\"}\n";
    for graphs in [
        GraphHandling::Reject,
        GraphHandling::Flatten,
        GraphHandling::Preserve,
    ] {
        let error = read_with(text.as_bytes(), with(graphs))
            .await
            .expect_err("E20");
        assert_eq!(error.code(), Some(ErrorCode::E20));
    }
}

#[tokio::test]
async fn the_number_of_counted_graphs_is_limited() {
    let limits = Limits {
        graphs: 1,
        line_bytes: NonZeroUsize::new(1024).expect("not zero"),
        ..Limits::default()
    };
    let options = with(GraphHandling::Flatten).with_limits(limits);
    let error = read_with(GRAPHS.as_bytes(), options)
        .await
        .expect_err("E24");
    assert_eq!(error.code(), Some(ErrorCode::E24));
    let options = with(GraphHandling::Preserve).with_limits(limits);
    read_with(GRAPHS.as_bytes(), options)
        .await
        .expect("a graph-aware reader counts nothing");
}
