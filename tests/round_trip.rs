//! Every construct survives writing and reading, in both forms.

mod strategies;
mod support;

use owl_json_codec::{
    AxiomEntry, AxiomGraph, DocumentForm, Extension, Header, ImportEntry, ImportLocation, Prefixes,
};
use owl_structural_model::{Axiom, AxiomKind, OntologyId};
use proptest::{prelude::*, strategy::ValueTree, test_runner::TestRunner};
use support::{Document, read_graphs, write};

fn prefixes() -> Prefixes {
    let mut prefixes = Prefixes::default();
    for (label, iri) in [
        ("", "urn:x:"),
        ("a", "http://e/a#"),
        ("ab", "http://e/a#b-"),
        ("é", "http://e/é/"),
    ] {
        let iri = iri_rfc3987::Iri::known(iri);
        prefixes.declare(label, iri).expect("a valid prefix");
    }
    prefixes
}

fn header() -> impl Strategy<Value = Header> {
    let location = proptest::sample::select(
        ["units.ttl", "../a/%20.ttl", "https://e/f?x#y", "s3://b/k"].as_slice(),
    );
    let import = (strategies::iri(), proptest::collection::vec(location, 0..3));
    (
        any::<bool>(),
        proptest::option::of((strategies::iri(), proptest::option::of(strategies::iri()))),
        proptest::collection::vec(import, 0..3),
        strategies::annotations(),
    )
        .prop_map(|(shorten, id, imports, annotations)| {
            let (ontology, version) =
                id.map_or((None, None), |(iri, version)| (Some(iri), version));
            let id = OntologyId::try_new(ontology, version).expect("a valid identity");
            let mut header = Header::new(id).with_extension(Extension::Graph);
            if shorten {
                header = header.with_prefixes(prefixes());
            }
            for (iri, locations) in imports {
                let entry = locations
                    .into_iter()
                    .fold(ImportEntry::new(iri), |entry, text| {
                        entry.with_location(ImportLocation::try_new(text).expect("a location"))
                    });
                header = header.with_import(entry);
            }
            for annotation in annotations.as_slice() {
                header = header.with_annotation(annotation.clone());
            }
            header
        })
}

fn entry() -> impl Strategy<Value = AxiomEntry> {
    let graph = proptest::option::of(strategies::iri())
        .prop_map(|graph| graph.map_or(AxiomGraph::Default, AxiomGraph::Named));
    (strategies::axiom(), graph).prop_map(|(axiom, graph)| AxiomEntry::new(axiom, graph))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
}

async fn check(document: &Document) {
    let mut texts = Vec::new();
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let text = write(document, form).await.expect("writable");
        let found = read_graphs(&text)
            .await
            .unwrap_or_else(|error| panic!("{error}\n{text}"));
        assert_eq!(found, *document, "{text}");
        // Equality of the model ignores the order of sets. The text does not.
        assert_eq!(write(&found, form).await.expect("writable"), text);
        texts.push(write(&found, DocumentForm::Lines).await.expect("writable"));
    }
    assert_eq!(texts[0], texts[1], "both forms hold the same values");
}

proptest! {
    #[test]
    fn generated_documents_survive(
        header in header(),
        entries in proptest::collection::vec(entry(), 0..6),
    ) {
        let document = Document { header, entries, notices: Vec::new() };
        runtime().block_on(check(&document));
    }
}

#[test]
fn every_axiom_kind_is_generated_and_survives() {
    let mut runner = TestRunner::deterministic();
    let mut entries: Vec<AxiomEntry> = Vec::new();
    for family in strategies::families() {
        for _ in 0..24 {
            let axiom: Axiom = family.new_tree(&mut runner).expect("a value").current();
            let annotations = strategies::annotations().new_tree(&mut runner);
            let annotations = annotations.expect("a value").current();
            entries.push(axiom.with_annotations(annotations).into());
        }
    }
    for kind in AxiomKind::ALL {
        let found = entries.iter().any(|entry| entry.axiom().kind() == kind);
        assert!(found, "{kind:?}");
    }
    let document = Document {
        header: Header::default().with_prefixes(prefixes()),
        entries,
        notices: Vec::new(),
    };
    runtime().block_on(async {
        check(&document).await;
        let text = write(&document, DocumentForm::Lines)
            .await
            .expect("writable");
        for construct in owl_json_codec::Construct::ALL {
            let key = format!("{{\"{construct}\":");
            assert!(text.contains(&key), "{construct} is not covered");
        }
    });
}
