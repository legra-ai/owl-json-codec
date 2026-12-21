//! The labels of anonymous individuals in the canonical form.

mod support;

use std::collections::HashSet;

use owl_json_codec::CanonicalLimits;
use proptest::prelude::*;
use sha2::{Digest, Sha256};
use sort_governor::SortSpec;
use support::{
    canonical::{Sorter, renamed, reordered, shuffled},
    read_graphs,
};

/// Documents that the specification gives only a hash for.
#[tokio::test]
async fn long_documents_have_the_specified_hash() {
    let header = "{\"owlJson\":\"1\",\"prefixes\":{\"\":\"http://example.org/family#\"}}\n";
    let contacts = |cities: usize| {
        let lines = (0..1000).map(|contact| {
            let city = contact % cities;
            format!(
                "{{\"ObjectPropertyAssertion\":[\":knows\",\"_:ann\",\"_:c{contact}\"]}}\n\
                 {{\"ObjectPropertyAssertion\":[\":address\",\"_:c{contact}\",\"_:a{contact}\"]}}\n\
                 {{\"DataPropertyAssertion\":[\":city\",\"_:a{contact}\",{{\"Literal\":[\"City {city}\"]}}]}}\n"
            )
        });
        lines.collect::<String>()
    };
    let members: Vec<String> = (0..8000).map(|index| format!("\"_:m{index}\"")).collect();
    let alike = format!("{{\"DifferentIndividuals\":[{}]}}\n", members.join(","));
    let numbers = (0..8000).map(|index| {
        format!(
            "{{\"DataPropertyAssertion\":[\":number\",\"_:m{index}\",{{\"Literal\":[\"{index}\"]}}]}}\n"
        )
    });
    let numbered = numbers.fold(alike.clone(), |text, line| text + &line);

    let sorter = Sorter::new();
    for (body, expected) in [
        (
            contacts(1),
            "7e617d80cade31460bdb128a6e48243c12124c21c8ee394fc9be2e4918ad8b02",
        ),
        (
            contacts(3),
            "0602deca3f5e17a2a03ce23edd70374de7d92e532a53ea31778cc5b714398542",
        ),
        (
            alike,
            "a25009b29b4dd92dc3e145ace6ea711352dc34cfaf46540bf2ca67697ed7078b",
        ),
        (
            numbered,
            "61d1bf903485fe8f4b168f15750a2f4f4cf21a26e43542ec697edbb110d4b73b",
        ),
    ] {
        let text = format!("{header}{body}");
        for text in [shuffled(&text, 1), text] {
            let found = sorter.canonical_text(&text).await.expect("canonical");
            let hash: String = Sha256::digest(found)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(hash, expected, "{}", &text[..300]);
        }
    }
}

/// All ways to choose some of `edges`, as documents that `write` makes.
async fn forms(edges: &[Vec<usize>], write: impl Fn(&[&Vec<usize>]) -> String) -> usize {
    let sorter = Sorter::new();
    let mut forms = HashSet::new();
    for chosen in 0..1_u32 << edges.len() {
        let edges = edges.iter().enumerate();
        let edges: Vec<&Vec<usize>> = edges
            .filter(|(index, _)| chosen >> index & 1 == 1)
            .map(|(_, edge)| edge)
            .collect();
        let text = format!("{{\"owlJson\":\"1\"}}\n{}", write(&edges));
        forms.insert(sorter.canonical_text(&text).await.expect("canonical"));
    }
    forms.len()
}

fn individuals(numbers: &[usize]) -> String {
    let names: Vec<String> = numbers
        .iter()
        .map(|number| format!("\"_:x{number}\""))
        .collect();
    names.join(",")
}

/// The number of canonical forms is the number of graphs up to a renaming.
/// Those numbers are known: see <https://oeis.org/A000088>,
/// <https://oeis.org/A000273> and, for the sets of sets, Burnside's lemma in
/// `scripts/test_canonical_reference.py`.
#[tokio::test]
async fn small_graphs_have_as_many_forms_as_there_are_graphs() {
    let axioms = |construct: &'static str, first: &'static str| {
        move |edges: &[&Vec<usize>]| {
            let everyone =
                (0..5).map(|x| format!("{{\"ClassAssertion\":[\"<e:C>\",\"_:x{x}\"]}}\n"));
            let edges = edges
                .iter()
                .map(|edge| format!("{{\"{construct}\":[{first}{}]}}\n", individuals(edge)));
            everyone.chain(edges).collect::<String>()
        }
    };
    let pairs = |size: usize| {
        let pairs = (0..size).flat_map(move |x| (0..size).map(move |y| vec![x, y]));
        pairs.collect::<Vec<_>>()
    };
    let undirected: Vec<Vec<usize>> = pairs(5).into_iter().filter(|p| p[0] < p[1]).collect();
    let directed: Vec<Vec<usize>> = pairs(4).into_iter().filter(|p| p[0] != p[1]).collect();
    let sets: Vec<Vec<usize>> = (1..15_usize)
        .map(|set| (0..4).filter(|x| set >> x & 1 == 1).collect())
        .collect();
    let one_axiom = |edges: &[&Vec<usize>]| {
        let sets: Vec<String> = edges
            .iter()
            .map(|edge| format!("{{\"ObjectOneOf\":[{}]}}", individuals(edge)))
            .collect();
        format!(
            "{{\"DisjointClasses\":[\"<e:C>\",{{\"ObjectOneOf\":[{}]}},{}]}}\n",
            individuals(&[0, 1, 2, 3]),
            [vec!["\"<e:D>\"".to_owned()], sets].concat().join(",")
        )
    };
    assert_eq!(
        forms(&undirected, axioms("DifferentIndividuals", "")).await,
        34
    );
    let related = axioms("ObjectPropertyAssertion", "\"<e:p>\",");
    assert_eq!(forms(&directed, related).await, 218);
    assert_eq!(forms(&sets, one_axiom).await, 996);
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
            work_per_byte: 32,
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
