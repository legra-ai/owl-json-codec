//! Input made to harm the reader: always a typed error, never a panic, and no
//! more memory or time than the limits allow.

mod support;

use std::num::NonZeroUsize;

use owl_json_codec::{
    ErrorCode, ErrorKind, GraphHandling, LimitKind, Limits, NestingDepth, OwlJsonReader, ReadError,
    ReadOptions,
};
use support::{read_from, scope};

fn size(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("not zero")
}

/// Small limits, all of which some mutation can reach.
fn options() -> ReadOptions {
    ReadOptions::default()
        .with_graphs(GraphHandling::Flatten)
        .with_limits(Limits {
            line_bytes: size(600),
            nesting_depth: NestingDepth::try_new(12).expect("valid"),
            operands: size(6),
            prefixes: 3,
            expanded_bytes: size(300),
            graphs: 2,
            graph_bytes: 40,
        })
}

const LINES: &str = r#"{"owlJson":"1","extensions":["graph"],"prefixes":{"":"http://e/","é":"urn:x:"},"ontology":"<urn:o>","version":":v","imports":["<urn:i>",[":j","a.owl"]],"annotations":[{"Annotation":["rdfs:label",{"Literal":["\u0061\ud83d\ude00","@en"]}]}]}
{"SubClassOf":[{"ObjectIntersectionOf":[":A",{"ObjectComplementOf":":B"}]},{"DataSomeValuesFrom":[":p",{"DatatypeRestriction":["xsd:int","xsd:minInclusive",{"Literal":["1","xsd:int"]}]}]}],"graph":":g"}
{"ClassAssertion":[{"ObjectMinCardinality":["2",{"ObjectInverseOf":":r"}]},"_:é1"],"annotations":[{"Annotation":["rdfs:comment","_:b"],"annotations":[{"Annotation":["rdfs:seeAlso",":c"]}]}]}
{"HasKey":[":A",[":r"],[":p"]]}
"#;

fn pretty() -> String {
    let (header, axioms) = LINES.split_once('\n').expect("two lines");
    let axioms = axioms.trim_end().replace('\n', ",\n");
    let header = header.strip_suffix('}').expect("an object");
    format!("{header},\n\"axioms\":[{axioms}]}}")
}

/// Read to the end. Every error must know its place, inside the document.
async fn outcome(bytes: &[u8]) -> Result<usize, ErrorCode> {
    match read_from(bytes, options()).await {
        Ok(document) => Ok(document.entries.len()),
        Err(error) => {
            let found = error.document().expect("the source never fails");
            assert!(
                found.position().byte_offset() <= bytes.len() as u64,
                "{error}"
            );
            Err(found.code())
        }
    }
}

#[tokio::test]
async fn a_document_cut_at_any_byte_is_an_error() {
    let pretty = pretty();
    assert_eq!(outcome(LINES.as_bytes()).await, Ok(3));
    assert_eq!(outcome(pretty.as_bytes()).await, Ok(3));
    for cut in 0..LINES.len() {
        let found = outcome(&LINES.as_bytes()[..cut]).await;
        // After a line feed the document is complete.
        let complete = LINES.as_bytes()[..cut].ends_with(b"\n");
        assert_eq!(found.is_ok(), complete, "{cut}");
    }
    for cut in 0..pretty.len() {
        assert!(outcome(&pretty.as_bytes()[..cut]).await.is_err(), "{cut}");
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((mixed ^ (mixed >> 31)) % end as u64).expect("below a usize")
    }

    /// Change, drop, repeat or insert a few bytes.
    fn mutate(&mut self, bytes: &mut Vec<u8>) {
        const TOKENS: [&[u8]; 14] = [
            b"\"", b"\\", b"{", b"}", b"[", b"]", b",", b":", b"\n", b"\r", b"\\ud800", b"\xff",
            b"null", b"_:",
        ];
        for _ in 0..=self.below(3) {
            let at = self.below(bytes.len());
            let end = (at + self.below(40)).min(bytes.len());
            match self.below(4) {
                0 => bytes[at] = u8::try_from(self.below(256)).expect("a byte"),
                1 => drop(bytes.drain(at..end)),
                2 => {
                    let part = bytes[at..end].to_vec();
                    bytes.splice(at..at, part);
                }
                _ => {
                    let token = TOKENS[self.below(TOKENS.len())];
                    bytes.splice(at..at, token.iter().copied());
                }
            }
        }
    }
}

#[tokio::test]
async fn mutated_documents_never_panic() {
    let mut random = Random(42);
    let mut codes = std::collections::BTreeSet::new();
    for text in [LINES.to_owned(), pretty()] {
        for _ in 0..20_000 {
            let mut bytes = text.clone().into_bytes();
            random.mutate(&mut bytes);
            codes.extend(outcome(&bytes).await.err());
        }
    }
    assert!(codes.len() > 15, "{codes:?}");
}

#[tokio::test]
async fn deep_nesting_is_an_error_wherever_it_is() {
    let header = "{\"owlJson\":\"1\"}\n";
    for open in [
        "[",
        "{\"a\":",
        "{\"ObjectComplementOf\":",
        "{\"DataComplementOf\":",
        "{\"Annotation\":[\"rdfs:label\",\"_:a\"],\"annotations\":[",
    ] {
        let deep = open.repeat(100_000);
        for text in [
            deep.clone(),
            format!("{{\"owlJson\":\"1\",\"imports\":{deep}"),
            format!("{{\"owlJson\":\"1\",\"axioms\":[{deep}"),
            format!("{header}{{\"SubClassOf\":[{deep}"),
            format!("{header}{{\"DatatypeDefinition\":[\"xsd:int\",{deep}"),
            format!("{header}{{\"Class\":\"owl:Thing\",\"annotations\":[{deep}"),
        ] {
            let found = read_from(text.as_bytes(), ReadOptions::default()).await;
            assert!(found.is_err(), "{}", &text[..60]);
        }
    }
}

/// Every colon used to decode the string before it again, which takes hours
/// for this header.
#[tokio::test]
async fn repeated_colons_do_not_repeat_work() {
    let name = "a".repeat(8 << 20);
    let text = format!("{{\"{name}\"{}", ":".repeat(4 << 20));
    let error = read_from(text.as_bytes(), ReadOptions::default())
        .await
        .expect_err("not a header");
    assert_eq!(error.code(), Some(ErrorCode::E05));
}

#[tokio::test]
async fn an_escaped_axioms_member_is_still_found() {
    let name: String = "axioms"
        .bytes()
        .map(|byte| format!("\\u{byte:04x}"))
        .collect();
    let text = format!("{{\"owlJson\":\"1\",\"{name}\":[{{\"Class\":\"owl:Thing\"}}]}}");
    let document = read_from(text.as_bytes(), ReadOptions::default()).await;
    assert_eq!(document.expect("valid").entries.len(), 1);
}

async fn limit_of(text: &str, limits: Limits) -> Result<(), (LimitKind, u64, String)> {
    let options = ReadOptions::default()
        .with_graphs(GraphHandling::Flatten)
        .with_limits(limits);
    let Err(error) = support::read_with(text.as_bytes(), options).await else {
        return Ok(());
    };
    let found = error.document().expect("a document error");
    let ErrorKind::Limit(kind) = found.kind() else {
        panic!("{error}");
    };
    let path = found.path().to_string();
    Err((*kind, found.position().byte_offset(), path))
}

/// A short name can stand for a long IRI, so a small line can ask for a lot
/// of memory.
#[tokio::test]
async fn expanded_names_are_limited_per_axiom() {
    // Each name stands for 100 bytes.
    let namespace = format!("urn:{}", "x".repeat(95));
    let header = format!("{{\"owlJson\":\"1\",\"prefixes\":{{\"\":\"{namespace}\"}}}}\n");
    let axiom = "{\"DisjointClasses\":[\":a\",\":b\",\":c\"]}\n";
    let with = |bytes| Limits {
        expanded_bytes: size(bytes),
        ..Limits::default()
    };
    // Every axiom counts for itself.
    let text = format!("{header}{axiom}{axiom}");
    assert_eq!(limit_of(&text, with(300)).await, Ok(()));
    let kind = LimitKind::ExpandedBytes { limit: 299 };
    let at = header.len() + axiom.find("\":c\"").expect("the third name");
    let path = "$.DisjointClasses[2]".to_owned();
    assert_eq!(
        limit_of(&text, with(299)).await,
        Err((kind, at as u64, path))
    );
    // Full IRIs take no more than their text.
    let full = "{\"owlJson\":\"1\"}\n{\"DisjointClasses\":[\"<urn:a>\",\"<urn:b>\"]}\n";
    assert_eq!(limit_of(full, with(1)).await, Ok(()));

    // All members of the header count together.
    let header = format!(
        "{{\"imports\":[\":a\",\":b\"],\"ontology\":\":o\",\"owlJson\":\"1\",\"prefixes\":{{\"\":\"{namespace}\"}}}}\n"
    );
    assert_eq!(limit_of(&header, with(300)).await, Ok(()));
    let found = limit_of(&header, with(299)).await;
    let (_, _, path) = found.expect_err("too much");
    assert_eq!(path, "$.ontology");
}

#[tokio::test]
async fn the_default_limits_stop_an_amplified_line() {
    let namespace = format!("urn:{}", "x".repeat(8 << 20));
    let names = vec!["\":a\""; 100_000].join(",");
    let text = format!(
        "{{\"owlJson\":\"1\",\"prefixes\":{{\"\":\"{namespace}\"}}}}\n{{\"DisjointClasses\":[{names}]}}\n"
    );
    let found: Result<_, ReadError> = read_from(text.as_bytes(), ReadOptions::default()).await;
    assert_eq!(found.expect_err("800 GB").code(), Some(ErrorCode::E24));
}

/// A flattening reader keeps the graph names until the end of the document.
#[tokio::test]
async fn graph_names_are_limited_together() {
    let header = "{\"owlJson\":\"1\",\"extensions\":[\"graph\"]}\n";
    let first = "{\"Class\":\"owl:Thing\",\"graph\":\"<urn:g:1>\"}\n";
    let second = "{\"Class\":\"owl:Thing\",\"graph\":\"<urn:g:2>\"}\n";
    let lines = format!("{header}{first}{first}{second}");
    let with = |graphs, graph_bytes| Limits {
        graphs,
        graph_bytes,
        ..Limits::default()
    };
    assert_eq!(limit_of(&lines, with(2, 14)).await, Ok(()));
    let at = header.len() + 2 * first.len() + second.find("\"<").expect("the graph");
    let expected = |kind| Err((kind, at as u64, "$.graph".to_owned()));
    let kind = LimitKind::GraphBytes { limit: 13 };
    assert_eq!(limit_of(&lines, with(2, 13)).await, expected(kind));
    let kind = LimitKind::Graphs { limit: 1 };
    assert_eq!(limit_of(&lines, with(1, 14)).await, expected(kind));

    let header = header.trim_end().trim_end_matches('}');
    let (first, second) = (first.trim_end(), second.trim_end());
    let pretty = format!("{header},\"axioms\":[{first},{second}]}}");
    let (kind, at, path) = limit_of(&pretty, with(1, 14)).await.expect_err("too many");
    assert_eq!(kind, LimitKind::Graphs { limit: 1 });
    assert_eq!(at, pretty.find("\"<urn:g:2").expect("the graph") as u64);
    assert_eq!(path, "$.axioms[1].graph");
}

#[tokio::test]
async fn many_prefixes_and_a_huge_string_are_errors() {
    let prefixes: Vec<String> = (0..5000).map(|n| format!("\"p{n}\":\"urn:{n}\"")).collect();
    let text = format!(
        "{{\"owlJson\":\"1\",\"prefixes\":{{{}}}}}\n",
        prefixes.join(",")
    );
    let found = limit_of(&text, Limits::default()).await;
    let (kind, ..) = found.expect_err("too many");
    assert_eq!(kind, LimitKind::Prefixes { limit: 4096 });

    // The source never ends, and the reader stops at the limit.
    let source = tokio::io::AsyncReadExt::chain(
        b"{\"owlJson\":\"1\"}\n{\"Class\":\"".as_slice(),
        tokio::io::repeat(b'a'),
    );
    let limits = Limits {
        line_bytes: size(1 << 20),
        ..Limits::default()
    };
    let options = ReadOptions::default().with_limits(limits);
    let mut reader = OwlJsonReader::new(source, scope(), options);
    let error = reader.next_axiom().await.expect_err("too long");
    assert_eq!(error.code(), Some(ErrorCode::E24));
    let next = reader.next_axiom().await;
    assert!(matches!(next, Err(ReadError::Stopped)));
}
