//! The limits on labelling anonymous individuals.

mod support;

use std::collections::BTreeSet;

use owl_json_codec::{CanonicalLimits, ErrorCode, LabellingLimit, WriteError};
use sort_governor::SortSpec;
use support::{
    Document,
    canonical::{Shuffle, Sorter, shuffled, vectors},
    read_graphs,
};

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

/// A graph in which everybody has `degree` neighbours, and nobody stands out.
fn regular(size: usize, degree: usize, seed: u64) -> String {
    let mut shuffle = Shuffle::new(seed);
    let mut ends: Vec<usize> = (0..size * degree).map(|end| end % size).collect();
    let pairs = loop {
        shuffle.shuffle(&mut ends);
        let pairs: BTreeSet<(usize, usize)> = ends
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[x, y]| (x.min(y), x.max(y)))
            .filter(|(x, y)| x != y)
            .collect();
        if pairs.len() == size * degree / 2 {
            break pairs;
        }
    };
    let lines = pairs
        .iter()
        .map(|(x, y)| format!("{{\"DifferentIndividuals\":[\"_:x{x}\",\"_:x{y}\"]}}\n"));
    format!("{{\"owlJson\":\"1\"}}\n{}", lines.collect::<String>())
}

/// Whether `document` has a canonical form within `limits`.
async fn succeeds(sorter: &Sorter, document: &Document, limits: CanonicalLimits) -> bool {
    match sorter.limited(document, SortSpec::new(0, 0), limits).await {
        Ok(_) => true,
        Err(error) => {
            assert_eq!(error.code(), Some(ErrorCode::E23), "{error}");
            false
        }
    }
}

/// Find the least limit that is enough for a document. Copies with other
/// labels, short and long, and in another order need exactly the same.
#[tokio::test]
async fn failing_does_not_depend_on_labels_or_order() {
    let work = |work| CanonicalLimits {
        work,
        work_per_byte: 0,
        ..CanonicalLimits::default()
    };
    let memory = |bytes| CanonicalLimits {
        cluster_bytes: usize::try_from(bytes).expect("a size"),
        ..CanonicalLimits::default()
    };
    let limits: [&dyn Fn(u64) -> CanonicalLimits; 2] = [&work, &memory];

    let mut texts: Vec<String> = vectors().into_iter().map(|(text, _)| text).collect();
    for seed in 0..4 {
        texts.extend([
            regular(8, 3, seed),
            regular(10, 3, seed),
            regular(9, 4, seed),
        ]);
    }
    let sorter = Sorter::new();
    for text in texts {
        let document = read_graphs(&text).await.expect("valid");
        let mut copies = Vec::new();
        for seed in 0..6 {
            let copy = shuffled(&text, seed);
            copies.push(read_graphs(&copy).await.expect("valid"));
        }
        for limits in limits {
            let (mut fails, mut enough) = (0, 1 << 28);
            while enough - fails > 1 {
                let middle = u64::midpoint(fails, enough);
                if succeeds(&sorter, &document, limits(middle)).await {
                    enough = middle;
                } else {
                    fails = middle;
                }
            }
            for copy in &copies {
                assert!(succeeds(&sorter, copy, limits(enough)).await, "{text}");
                let less = succeeds(&sorter, copy, limits(fails)).await;
                assert!(!less || fails == 0, "{text}");
            }
        }
    }
}
