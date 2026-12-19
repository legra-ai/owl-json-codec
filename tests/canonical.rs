//! The canonical form: one byte sequence per ontology document.

mod strategies;
mod support;

use std::sync::Arc;

use owl_json_codec::{CanonicalWriter, ErrorCode, WriteError};
use proptest::prelude::*;
use serde_json::Value;
use sort_governor::{SortSpec, SorterConfig, SorterHandle, StaticPressure};
use support::{Document, files, name, read_graphs, write};

/// A sorter with its own scratch directory.
struct Sorter {
    handle: SorterHandle,
    _scratch: tempfile::TempDir,
}

impl Sorter {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        let pressure = Arc::new(StaticPressure::new(256 << 20, 0));
        let config = SorterConfig::from_fd_limit(256);
        let handle = SorterHandle::spawn(config, 160, pressure, scratch.path().to_owned());
        Self {
            handle,
            _scratch: scratch,
        }
    }

    async fn canonical(
        &self,
        document: &Document,
        estimate: SortSpec,
    ) -> Result<String, WriteError> {
        let mut writer = CanonicalWriter::new(&self.handle, &document.header, estimate).await?;
        for entry in &document.entries {
            writer.push_entry(entry).await?;
        }
        Ok(String::from_utf8(writer.finish(Vec::new()).await?).expect("UTF-8"))
    }

    async fn canonical_text(&self, text: &str) -> Result<String, WriteError> {
        let document = read_graphs(text).await.expect("a valid document");
        self.canonical(&document, SortSpec::new(100, 10_000)).await
    }
}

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
async fn labels_are_numbered_by_first_occurrence() {
    let sorter = Sorter::new();
    // Masked, the property assertion sorts before the class assertions, and
    // gives z the first number. The header comes before every axiom.
    let text = |x: &str, y: &str, z: &str, w: &str| {
        format!(
            r#"{{"owlJson":"1","prefixes":{{"":"http://e/"}},"annotations":[{{"Annotation":[":by","_:{w}"]}}]}}
{{"ObjectPropertyAssertion":[":p","_:{y}","_:{z}"]}}
{{"ClassAssertion":[":B","_:{y}"]}}
{{"ClassAssertion":[":A","_:{z}"]}}
{{"DifferentIndividuals":["_:{z}",":c","_:{y}"]}}
{{"ClassAssertion":[":C","_:{x}"]}}
"#
        )
    };
    let found = sorter.canonical_text(&text("x", "y", "z", "w")).await;
    let expected = r#"{"annotations":[{"Annotation":["<http://e/by>","_:b0"]}],"owlJson":"1"}
{"ClassAssertion":["<http://e/A>","_:b1"]}
{"ClassAssertion":["<http://e/B>","_:b2"]}
{"ClassAssertion":["<http://e/C>","_:b3"]}
{"DifferentIndividuals":["<http://e/c>","_:b1","_:b2"]}
{"ObjectPropertyAssertion":["<http://e/p>","_:b2","_:b1"]}
"#;
    assert_eq!(found.expect("canonical"), expected);
    for names in [
        ["a", "b", "c", "d"],
        ["d", "c", "b", "a"],
        ["b3", "b2", "b1", "b0"],
    ] {
        let [x, y, z, w] = names;
        let found = sorter.canonical_text(&text(x, y, z, w)).await;
        assert_eq!(found.expect("canonical"), expected, "{names:?}");
    }
    // Another connection of the same individuals is another ontology.
    let other = text("x", "y", "z", "w").replace("_:y\",\"_:z", "_:z\",\"_:y");
    let found = sorter.canonical_text(&other).await.expect("canonical");
    assert_ne!(found, expected);
}

#[tokio::test]
async fn individuals_that_cannot_be_told_apart_are_an_error() {
    let sorter = Sorter::new();
    for lines in [
        "{\"ClassAssertion\":[\"owl:Thing\",\"_:a\"]}\n{\"ClassAssertion\":[\"owl:Thing\",\"_:b\"]}\n",
        "{\"SameIndividual\":[\"_:a\",\"_:b\"]}\n",
    ] {
        let text = format!("{{\"owlJson\":\"1\"}}\n{lines}");
        let error = sorter.canonical_text(&text).await.expect_err("ambiguous");
        assert_eq!(error.code(), Some(ErrorCode::E23), "{error}");
    }
    // One individual twice is no ambiguity.
    let text = "{\"owlJson\":\"1\"}\n{\"SameIndividual\":[\"_:a\",\"_:a\"]}\n{\"SameIndividual\":[\"_:a\",\"_:a\",\"_:a\"]}\n";
    let found = sorter.canonical_text(text).await.expect("canonical");
    assert_eq!(
        found,
        "{\"owlJson\":\"1\"}\n{\"SameIndividual\":[\"_:b0\",\"_:b0\"]}\n"
    );
}

/// Reverse every array that stands for a set. This works on plain JSON, so
/// that it shares no code with the writer under test.
fn reverse_sets(value: &mut Value) {
    const SETS: [&str; 15] = [
        "EquivalentClasses",
        "DisjointClasses",
        "ObjectIntersectionOf",
        "ObjectUnionOf",
        "ObjectOneOf",
        "EquivalentObjectProperties",
        "DisjointObjectProperties",
        "EquivalentDataProperties",
        "DisjointDataProperties",
        "SameIndividual",
        "DifferentIndividuals",
        "DataIntersectionOf",
        "DataUnionOf",
        "DataOneOf",
        "annotations",
    ];
    match value {
        Value::Array(items) => items.iter_mut().for_each(reverse_sets),
        Value::Object(members) => {
            for (name, value) in members {
                reverse_sets(value);
                let Value::Array(items) = value else { continue };
                match name.as_str() {
                    "DisjointUnion" => items[1..].reverse(),
                    "InverseObjectProperties" => items.reverse(),
                    "HasKey" => {
                        for list in &mut items[1..] {
                            list.as_array_mut().expect("a list").reverse();
                        }
                    }
                    "DatatypeRestriction" => {
                        items[1..].reverse();
                        items[1..]
                            .as_chunks_mut::<2>()
                            .0
                            .iter_mut()
                            .for_each(|pair| pair.reverse());
                    }
                    name if SETS.contains(&name) => {
                        // A repeated element changes nothing either.
                        items.reverse();
                        items.extend(items.last().cloned());
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// The same ontology in another order.
fn reordered(text: &str) -> String {
    let mut lines = text.lines();
    let header = lines.next().expect("a header");
    let mut axioms: Vec<String> = lines
        .map(|line| {
            let mut value: Value = serde_json::from_str(line).expect("JSON");
            reverse_sets(&mut value);
            value.to_string()
        })
        .collect();
    axioms.reverse();
    axioms.extend(axioms.first().cloned());
    format!("{header}\n{}\n", axioms.join("\n"))
}

#[tokio::test]
async fn order_and_form_do_not_matter() {
    let sorter = Sorter::new();
    for path in files("examples") {
        let name = name(&path);
        if name.ends_with(".pretty.owj") {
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
    let lines = sorter.canonical_text(&read("primer.owj")).await;
    let pretty = sorter.canonical_text(&read("primer.pretty.owj")).await;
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
            let lines = owl_json_codec::DocumentForm::Lines;
            let text = write(&document, lines).await.expect("writable");
            let one = sorter.canonical_text(&text).await;
            let other = sorter.canonical_text(&reordered(&text)).await;
            match (one, other) {
                (Ok(one), Ok(other)) => {
                    assert_eq!(one, other, "{text}");
                    let again = sorter.canonical_text(&one).await.expect("canonical");
                    assert_eq!(again, one, "{text}");
                }
                (Err(one), Err(other)) => {
                    assert_eq!(one.code(), Some(ErrorCode::E23));
                    assert_eq!(other.code(), Some(ErrorCode::E23));
                }
                (one, other) => panic!("{text}\n{one:?}\n{other:?}"),
            }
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
