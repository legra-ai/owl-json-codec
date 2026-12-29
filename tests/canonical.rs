//! The canonical form: one byte sequence per ontology document.

mod strategies;
mod support;

use owl_json_codec::DocumentForm;
use proptest::prelude::*;
use sort_governor::SortSpec;
use support::{
    Document,
    canonical::{Sorter, renamed, reordered, vectors},
    files, name, read_graphs, write,
};

/// Check each axiom alone: its canonical line, whatever the input order.
#[tokio::test]
async fn each_rule_has_its_effect() {
    let sorter = Sorter::new();
    let header = r#"{"owlJson":"1","prefixes":{"":"http://e/"}}"#;
    for (line, expected) in [
        // Literals.
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["x","xsd:string"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["x"]}]}"#,
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a@b@de-CH","rdf:PlainLiteral"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["a@b","@de-ch"]}]}"#,
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["a@","rdf:PlainLiteral"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["a"]}]}"#,
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["jane.doe@example.com","rdf:PlainLiteral"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["jane.doe@example.com"]}]}"#,
        ),
        // Not valid, but of another datatype: unchanged.
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["tea","xsd:integer"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["tea","<http://www.w3.org/2001/XMLSchema#integer>"]}]}"#,
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["X","@EN-us","rtl"]}]}"#,
            r#"{"DataPropertyAssertion":["<http://e/p>","<http://e/a>",{"Literal":["X","@en-us","rtl"]}]}"#,
        ),
        (
            r#"{"DataPropertyAssertion":[":p",":a",{"Literal":["\u0041\u002f\u001F\u00e9\u007f"]}]}"#,
            "{\"DataPropertyAssertion\":[\"<http://e/p>\",\"<http://e/a>\",{\"Literal\":[\"A/\\u001fé\u{7f}\"]}]}",
        ),
        // Default fillers.
        (
            r#"{"SubClassOf":[{"ObjectMinCardinality":["1",":p","owl:Thing"]},{"DataMaxCardinality":["1",":p","rdfs:Literal"]}]}"#,
            r#"{"SubClassOf":[{"ObjectMinCardinality":["1","<http://e/p>"]},{"DataMaxCardinality":["1","<http://e/p>"]}]}"#,
        ),
        (
            r#"{"SubClassOf":[{"ObjectSomeValuesFrom":[":p","owl:Thing"]},":A"]}"#,
            r#"{"SubClassOf":[{"ObjectSomeValuesFrom":["<http://e/p>","<http://www.w3.org/2002/07/owl#Thing>"]},"<http://e/A>"]}"#,
        ),
        // Sets: sorted, without duplicates, at least two.
        (
            r#"{"DisjointClasses":[":B",{"ObjectComplementOf":":A"},":A",":B"]}"#,
            r#"{"DisjointClasses":["<http://e/A>","<http://e/B>",{"ObjectComplementOf":"<http://e/A>"}]}"#,
        ),
        (
            r#"{"DisjointClasses":[":A",":A",":A"]}"#,
            r#"{"DisjointClasses":["<http://e/A>","<http://e/A>"]}"#,
        ),
        (
            r#"{"DisjointUnion":[":Z",":B",":A",":B"]}"#,
            r#"{"DisjointUnion":["<http://e/Z>","<http://e/A>","<http://e/B>"]}"#,
        ),
        (
            r#"{"HasKey":[":A",[":q",{"ObjectInverseOf":":p"},":p",":q"],[":e",":d"]]}"#,
            r#"{"HasKey":["<http://e/A>",["<http://e/p>","<http://e/q>",{"ObjectInverseOf":"<http://e/p>"}],["<http://e/d>","<http://e/e>"]]}"#,
        ),
        (
            r#"{"DatatypeDefinition":[":t",{"DatatypeRestriction":["xsd:integer",":g",{"Literal":["1"]},":f",{"Literal":["2"]},":f",{"Literal":["1"]},":g",{"Literal":["1"]}]}]}"#,
            r#"{"DatatypeDefinition":["<http://e/t>",{"DatatypeRestriction":["<http://www.w3.org/2001/XMLSchema#integer>","<http://e/f>",{"Literal":["1"]},"<http://e/f>",{"Literal":["2"]},"<http://e/g>",{"Literal":["1"]}]}]}"#,
        ),
        // Lists keep their order.
        (
            r#"{"SubObjectPropertyOf":[{"ObjectPropertyChain":[":q",":p",":q"]},":r"]}"#,
            r#"{"SubObjectPropertyOf":[{"ObjectPropertyChain":["<http://e/q>","<http://e/p>","<http://e/q>"]},"<http://e/r>"]}"#,
        ),
        (
            r#"{"SubClassOf":[{"DataSomeValuesFrom":[":q",":p",":d"]},":A"]}"#,
            r#"{"SubClassOf":[{"DataSomeValuesFrom":["<http://e/q>","<http://e/p>","<http://e/d>"]},"<http://e/A>"]}"#,
        ),
        // Annotations at every level.
        (
            r#"{"Class":":A","annotations":[{"Annotation":[":q",":b"]},{"Annotation":[":p",":b"],"annotations":[{"Annotation":[":y",":b"]},{"Annotation":[":x",":b"]}]},{"Annotation":[":q",":b"]}]}"#,
            r#"{"Class":"<http://e/A>","annotations":[{"Annotation":["<http://e/p>","<http://e/b>"],"annotations":[{"Annotation":["<http://e/x>","<http://e/b>"]},{"Annotation":["<http://e/y>","<http://e/b>"]}]},{"Annotation":["<http://e/q>","<http://e/b>"]}]}"#,
        ),
    ] {
        let text = format!("{header}\n{line}\n");
        let found = sorter.canonical_text(&text).await.expect("canonical");
        assert_eq!(found, format!("{{\"owlJson\":\"1\"}}\n{expected}\n"));
    }
}

#[tokio::test]
async fn the_header_is_sorted_and_has_no_locations() {
    let sorter = Sorter::new();
    let one = r#"{"owlJson":"1","extensions":["graph"],"prefixes":{"":"http://e/"},"ontology":":o","version":":v","imports":[[":j","a.ttl"],":i",[":i","b.ttl"]],"annotations":[{"Annotation":[":q",":b"]},{"Annotation":[":p",":b"]}]}
{"Class":":B","graph":":g"}
{"Class":":A"}
{"Class":":B","graph":":g"}
"#;
    let expected = r#"{"annotations":[{"Annotation":["<http://e/p>","<http://e/b>"]},{"Annotation":["<http://e/q>","<http://e/b>"]}],"extensions":["graph"],"imports":["<http://e/i>","<http://e/j>"],"ontology":"<http://e/o>","owlJson":"1","version":"<http://e/v>"}
{"Class":"<http://e/A>"}
{"Class":"<http://e/B>","graph":"<http://e/g>"}
"#;
    assert_eq!(
        sorter.canonical_text(one).await.expect("canonical"),
        expected
    );
    let moved = one.replace("a.ttl", "https://elsewhere.example/x.ttl");
    assert_eq!(
        sorter.canonical_text(&moved).await.expect("canonical"),
        expected
    );
}

#[tokio::test]
async fn every_test_vector_has_its_expected_bytes() {
    let sorter = Sorter::new();
    for (text, expected) in vectors() {
        let mut texts = vec![text.clone(), expected.clone()];
        texts.extend((0..8).map(|seed| renamed(&reordered(&text), seed)));
        for text in texts {
            let found = sorter.canonical_text(&text).await.expect("canonical");
            assert_eq!(found, expected, "{text}");
        }
    }
}

#[tokio::test]
async fn duplicates_in_a_header_with_individuals_are_dropped() {
    let sorter = Sorter::new();
    let text = r#"{"owlJson":"1","annotations":[{"Annotation":["<e:q>","_:x"]},{"Annotation":["<e:q>","_:x"]}]}"#;
    assert_eq!(
        sorter
            .canonical_text(&format!("{text}\n"))
            .await
            .expect("canonical"),
        "{\"annotations\":[{\"Annotation\":[\"<e:q>\",\"_:b0\"]}],\"owlJson\":\"1\"}\n"
    );
}

#[tokio::test]
async fn order_and_form_do_not_matter() {
    let sorter = Sorter::new();
    for path in files("examples") {
        let name = name(&path);
        if name.ends_with(".owj") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("example");
        let one = sorter.canonical_text(&text).await.expect("canonical");
        let other = sorter.canonical_text(&reordered(&text)).await;
        assert_eq!(other.expect("canonical"), one, "{name}");
        let again = sorter.canonical_text(&one).await.expect("canonical");
        assert_eq!(again, one, "{name}: the canonical form is its own");
    }
    let read = |name: &str| {
        let path = format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(path).expect("example")
    };
    let lines = sorter.canonical_text(&read("primer.owjl")).await;
    let pretty = sorter.canonical_text(&read("primer.owj")).await;
    assert_eq!(lines.expect("canonical"), pretty.expect("canonical"));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]
    #[test]
    fn generated_ontologies_have_one_canonical_form(
        axioms in proptest::collection::vec(strategies::axiom(), 1..6),
    ) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        runtime.block_on(async {
            let sorter = Sorter::new();
            let document = Document {
                header: owl_json_codec::Header::default(),
                entries: axioms.into_iter().map(Into::into).collect(),
                notices: Vec::new(),
            };
            let lines = DocumentForm::Lines;
            let text = write(&document, lines).await.expect("writable");
            let one = sorter.canonical_text(&text).await.expect("canonical");
            for seed in 0..3 {
                let other = renamed(&reordered(&text), seed);
                let other = sorter.canonical_text(&other).await.expect("canonical");
                assert_eq!(other, one, "{text}");
            }
            let again = sorter.canonical_text(&one).await.expect("canonical");
            assert_eq!(again, one, "{text}");
        });
    }
}

/// Enough axioms to spill, with and without anonymous individuals.
#[tokio::test]
async fn sorting_on_disk_gives_the_same_bytes() {
    use std::fmt::Write;

    let sorter = Sorter::new();
    for anonymous in [false, true] {
        let mut text = String::from("{\"owlJson\":\"1\",\"prefixes\":{\"\":\"http://e/\"}}\n");
        for index in 0..30_000_u32 {
            // A permutation, so that the input is not sorted.
            let id = index.wrapping_mul(7919) % 30_000;
            let source = if anonymous { "_" } else { "" };
            writeln!(
                text,
                "{{\"ObjectPropertyAssertion\":[\":p{id}\",\"{source}:n{id}\",\"{source}:n{}\"]}}",
                (id + 1) % 30_000
            )
            .expect("text");
        }
        let document = read_graphs(&text).await.expect("valid");
        let unknown = sorter.canonical(&document, SortSpec::new(0, 0)).await;
        let unknown = unknown.expect("canonical");
        assert_eq!(unknown.lines().count(), 30_001);
        assert!(unknown.lines().skip(1).is_sorted(), "sorted by bytes");
        let reversed = sorter.canonical_text(&reordered(&text)).await;
        assert!(reversed.expect("canonical") == unknown, "order matters");
    }
}
