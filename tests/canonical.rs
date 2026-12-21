//! The canonical form: one byte sequence per ontology document.

mod strategies;
mod support;

use std::{collections::HashMap, path::Path, sync::Arc};

use owl_json_codec::{CanonicalLimits, CanonicalWriter, ErrorCode, LabellingLimit, WriteError};
use proptest::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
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
        self.limited(document, estimate, CanonicalLimits::default())
            .await
    }

    async fn limited(
        &self,
        document: &Document,
        estimate: SortSpec,
        limits: CanonicalLimits,
    ) -> Result<String, WriteError> {
        let writer = CanonicalWriter::new(&self.handle, &document.header, estimate).await?;
        let mut writer = writer.with_limits(limits);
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

/// The documents in `examples/canonical`, with their expected canonical form.
/// An independent script wrote those.
fn vectors() -> Vec<(String, String)> {
    let read = |path: &Path| std::fs::read_to_string(path).expect("example");
    let vectors: Vec<(String, String)> = files("examples/canonical")
        .iter()
        .filter_map(|path| {
            let expected = path.with_extension("canonical.owjl");
            expected.exists().then(|| (read(path), read(&expected)))
        })
        .collect();
    assert_eq!(vectors.len(), 13, "test vectors");
    vectors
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
async fn too_much_work_is_an_error_and_never_another_result() {
    let sorter = Sorter::new();
    let estimate = SortSpec::new(100, 10_000);
    let path = format!(
        "{}/examples/canonical/poison.owjl",
        env!("CARGO_MANIFEST_DIR")
    );
    let poison = std::fs::read_to_string(path).expect("example");
    let document = read_graphs(&poison).await.expect("valid");
    let limits = CanonicalLimits {
        work: 1 << 24,
        ..CanonicalLimits::default()
    };
    let error = sorter
        .limited(&document, estimate.clone(), limits)
        .await
        .expect_err("poison");
    assert_eq!(error.code(), Some(ErrorCode::E23), "{error}");

    let mut outcomes = [0; 2];
    for (text, expected) in vectors() {
        let document = read_graphs(&text).await.expect("valid");
        for shift in 0..24 {
            let limits = CanonicalLimits {
                work: 1 << shift,
                work_per_byte: 0,
                ..CanonicalLimits::default()
            };
            match sorter.limited(&document, estimate.clone(), limits).await {
                Ok(found) => {
                    outcomes[0] += 1;
                    assert_eq!(found, expected);
                }
                Err(WriteError::LabellingLimit(LabellingLimit::Work { limit })) => {
                    outcomes[1] += 1;
                    assert_eq!(limit, 1 << shift);
                }
                Err(error) => panic!("{error}"),
            }
        }
        let limits = CanonicalLimits {
            cluster_bytes: 1024,
            ..CanonicalLimits::default()
        };
        match sorter.limited(&document, estimate.clone(), limits).await {
            Ok(found) => assert_eq!(found, expected),
            Err(error) => assert_eq!(error.code(), Some(ErrorCode::E23)),
        }
    }
    assert!(outcomes.iter().all(|&count| count > 0), "{outcomes:?}");

    let limits = CanonicalLimits {
        cluster_bytes: 1,
        ..CanonicalLimits::default()
    };
    let line = "{\"DifferentIndividuals\":[\"_:x\",\"_:y\"]}\n";
    let document = read_graphs(&format!("{{\"owlJson\":\"1\"}}\n{line}")).await;
    let found = sorter
        .limited(&document.expect("valid"), estimate, limits)
        .await;
    assert!(matches!(
        found,
        Err(WriteError::LabellingLimit(LabellingLimit::ClusterBytes {
            limit: 1
        }))
    ));
}

/// The two documents that the specification gives only a hash for.
#[tokio::test]
async fn a_thousand_contacts_have_the_specified_hash() {
    let sorter = Sorter::new();
    let expected = [
        (
            1,
            "7e617d80cade31460bdb128a6e48243c12124c21c8ee394fc9be2e4918ad8b02",
        ),
        (
            3,
            "29020cad98e6d7521b550f3e20a2aeaa5085dc5f961ad7d2b4d570bd2d87e8b3",
        ),
    ];
    for (cities, expected) in expected {
        let mut text = String::from(
            "{\"owlJson\":\"1\",\"prefixes\":{\"\":\"http://example.org/family#\"}}\n",
        );
        for contact in 0..1000 {
            let city = contact % cities;
            text += &format!(
                "{{\"ObjectPropertyAssertion\":[\":knows\",\"_:ann\",\"_:c{contact}\"]}}\n\
                 {{\"ObjectPropertyAssertion\":[\":address\",\"_:c{contact}\",\"_:a{contact}\"]}}\n\
                 {{\"DataPropertyAssertion\":[\":city\",\"_:a{contact}\",{{\"Literal\":[\"City {city}\"]}}]}}\n"
            );
        }
        for text in [renamed(&reordered(&text), 1), text] {
            let found = sorter.canonical_text(&text).await.expect("canonical");
            let hash: String = Sha256::digest(found)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(hash, expected, "{cities} cities");
        }
    }
}

/// Look-alikes in every shape without a tangle take little more than one hash
/// of each line, however many there are.
#[tokio::test]
async fn look_alikes_without_a_tangle_need_little_work() {
    let sorter = Sorter::new();
    let edge = |one: &str, other: &str| {
        format!("{{\"ObjectPropertyAssertion\":[\"<e:p>\",\"_:{one}\",\"_:{other}\"]}}\n")
    };
    for shape in ["star", "nested", "chain", "parallel", "set"] {
        let mut text = String::from("{\"owlJson\":\"1\"}\n");
        // Two of each shape, so that nobody is unique.
        for root in ["x", "y"] {
            let name = |index: usize| format!("{root}{index}");
            for index in 1..1000 {
                match shape {
                    "star" => text += &edge(&name(0), &name(index)),
                    "nested" => text += &edge(&name(index / 10), &name(index)),
                    "chain" => text += &edge(&name(index - 1), &name(index)),
                    "parallel" => {
                        text += &edge(&name(index / 10), &name(index));
                        text += &edge(&name(index), &name(index / 10));
                    }
                    _ => {}
                }
            }
            if shape == "set" {
                let all: Vec<String> = (0..1000)
                    .map(|index| format!("\"_:{}\"", name(index)))
                    .collect();
                text += &format!("{{\"DifferentIndividuals\":[{}]}}\n", all.join(","));
                text += &edge(&name(0), &name(0));
            }
        }
        let limits = CanonicalLimits {
            work: 1 << 20,
            // Each individual of a set is hashed once with the whole set.
            work_per_byte: if shape == "set" { 4000 } else { 32 },
            ..CanonicalLimits::default()
        };
        let mut forms = Vec::new();
        for text in [renamed(&reordered(&text), 1), text] {
            let document = read_graphs(&text).await.expect("valid");
            let found = sorter.limited(&document, SortSpec::new(0, 0), limits).await;
            forms.push(found.unwrap_or_else(|error| panic!("{shape}: {error}")));
        }
        assert!(forms[0] == forms[1], "{shape}");
    }
}

/// Everybody knows everybody else, and each has an address: a tangle in which
/// all are interchangeable.
#[tokio::test]
async fn interchangeable_members_of_a_tangle_are_tried_once() {
    let sorter = Sorter::new();
    let mut text = String::from("{\"owlJson\":\"1\"}\n");
    for one in 0..20 {
        text += &format!("{{\"ObjectPropertyAssertion\":[\"<e:q>\",\"_:x{one}\",\"_:a{one}\"]}}\n");
        for other in (0..20).filter(|&other| other != one) {
            text += &format!(
                "{{\"ObjectPropertyAssertion\":[\"<e:p>\",\"_:x{one}\",\"_:x{other}\"]}}\n"
            );
        }
    }
    let found = sorter.canonical_text(&text).await.expect("canonical");
    let other = sorter.canonical_text(&renamed(&reordered(&text), 1)).await;
    assert_eq!(other.expect("canonical"), found);
}

/// Pairs that only their second member tells apart, enough to spill.
#[tokio::test]
async fn clusters_on_disk_give_the_same_bytes() {
    let sorter = Sorter::new();
    let mut text = String::from("{\"owlJson\":\"1\"}\n");
    for index in 0..10_000 {
        text += &format!(
            "{{\"ObjectPropertyAssertion\":[\"<e:child>\",\"_:x{index}\",\"_:y{index}\"]}}\n\
             {{\"DataPropertyAssertion\":[\"<e:name>\",\"_:y{index}\",{{\"Literal\":[\"{}\"]}}]}}\n",
            index / 2
        );
    }
    let found = sorter.canonical_text(&text).await.expect("canonical");
    let other = renamed(&reordered(&text), 1);
    let document = read_graphs(&other).await.expect("valid");
    let other = sorter.canonical(&document, SortSpec::new(0, 0)).await;
    assert!(other.expect("canonical") == found, "order matters");
}

/// Give the anonymous individuals of `text` other labels.
fn renamed(text: &str, seed: u64) -> String {
    fn rename(value: &mut Value, names: &mut HashMap<String, String>, seed: u64) {
        match value {
            Value::String(text) if text.starts_with("_:") => {
                let next = names.len() as u64;
                let name = names.entry(text.clone()).or_insert_with(|| {
                    // Odd, so that different numbers stay different.
                    let mixed = (next + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15 ^ (seed << 1));
                    format!("_:n{mixed}")
                });
                text.clone_from(name);
            }
            Value::Array(items) => items.iter_mut().for_each(|item| rename(item, names, seed)),
            Value::Object(members) => {
                for (name, value) in members {
                    if name != "Literal" {
                        rename(value, names, seed);
                    }
                }
            }
            _ => {}
        }
    }
    let mut names = HashMap::new();
    let lines = text.lines().map(|line| {
        let mut value: Value = serde_json::from_str(line).expect("JSON");
        rename(&mut value, &mut names, seed);
        format!("{value}\n")
    });
    lines.collect()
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
            let lines = owl_json_codec::DocumentForm::Lines;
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

/// Axioms that connect a few individuals in every way, so that most of them
/// are tied.
fn connected() -> impl Strategy<Value = Vec<String>> {
    let individual = || (0..7_u8).prop_map(|index| format!("\"_:x{index}\""));
    let axiom = prop_oneof![
        3 => (individual(), individual())
            .prop_map(|(a, b)| format!(r#"{{"ObjectPropertyAssertion":["<e:p>",{a},{b}]}}"#)),
        1 => (individual(), individual(), individual())
            .prop_map(|(a, b, c)| format!(r#"{{"DifferentIndividuals":[{a},{b},{c}]}}"#)),
        1 => (individual(), individual(), individual()).prop_map(|(a, b, c)| format!(
            r#"{{"ClassAssertion":[{{"ObjectOneOf":[{a},{b}]}},{c}],"annotations":[{{"Annotation":["<e:q>",{b}],"annotations":[{{"Annotation":["<e:q>",{a}]}},{{"Annotation":["<e:q>",{c}]}}]}}]}}"#
        )),
        1 => individual().prop_map(|a| format!(
            r#"{{"ClassAssertion":["<e:C>",{a}],"graph":"<e:g>"}}"#
        )),
    ];
    proptest::collection::vec(axiom, 1..12)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]
    #[test]
    fn tied_individuals_have_one_canonical_form(axioms in connected()) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        runtime.block_on(async {
            let sorter = Sorter::new();
            let header = r#"{"owlJson":"1","extensions":["graph"]}"#;
            let text = format!("{header}\n{}\n", axioms.join("\n"));
            let one = sorter.canonical_text(&text).await.expect("canonical");
            for seed in 0..4 {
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
