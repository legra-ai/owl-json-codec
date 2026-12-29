//! Resource limits: error `E24` where a limit is crossed, and no earlier.

mod support;

use std::num::NonZeroUsize;

use owl_json_codec::{ErrorCode, ErrorKind, LimitKind, Limits, NestingDepth, ReadOptions};
use support::read_with;

fn size(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("not zero")
}

async fn limit_of(text: &str, limits: Limits) -> Option<(LimitKind, u64)> {
    let options = ReadOptions::default().with_limits(limits);
    let error = read_with(text.as_bytes(), options).await.err()?;
    assert_eq!(error.code(), Some(ErrorCode::E24), "{error}");
    let found = error.document().expect("document error");
    let ErrorKind::Limit(kind) = found.kind() else {
        panic!("{error}");
    };
    Some((*kind, found.position().byte_offset()))
}

#[tokio::test]
async fn line_length() {
    let axiom = "{\"SubClassOf\":[\"owl:Nothing\",\"owl:Thing\"]}";
    let lines = format!("{{\"owlJson\":\"1\"}}\n{axiom}\n");
    let pretty = format!("{{\"owlJson\":\"1\",\"axioms\":[{axiom}]}}");
    let with = |bytes| Limits {
        line_bytes: size(bytes),
        ..Limits::default()
    };
    let limit = axiom.len();
    assert_eq!(limit_of(&lines, with(limit)).await, None);
    assert_eq!(limit_of(&pretty, with(limit)).await, None);
    let kind = LimitKind::LineBytes { limit: limit - 1 };
    let found = limit_of(&lines, with(limit - 1)).await;
    assert_eq!(found, Some((kind, 16 + limit as u64 - 1)));
    let found = limit_of(&pretty, with(limit - 1)).await;
    assert_eq!(found, Some((kind, 25 + limit as u64 - 1)));
    // The header and leading whitespace have the same limit.
    assert!(limit_of(&lines, with(10)).await.is_some());
    assert!(limit_of(&" ".repeat(100), with(10)).await.is_some());
    let endless = format!("{{\"owlJson\":\"1\"}}{}", " ".repeat(100));
    assert!(limit_of(&endless, with(20)).await.is_some());
}

#[tokio::test]
async fn an_error_before_the_line_limit_comes_first() {
    let text = format!(
        "{{\"owlJson\":\"1\"}}\n{{\"Class\":null,\"{}",
        "x".repeat(100)
    );
    let limits = Limits {
        line_bytes: size(40),
        ..Limits::default()
    };
    let options = ReadOptions::default().with_limits(limits);
    let error = read_with(text.as_bytes(), options).await.expect_err("E09");
    assert_eq!(error.code(), Some(ErrorCode::E09));
}

fn nested(levels: usize) -> String {
    let open = "{\"ObjectComplementOf\":".repeat(levels);
    let close = "}".repeat(levels);
    format!(
        "{{\"owlJson\":\"1\"}}\n{{\"SubClassOf\":[{open}\"owl:Thing\"{close},\"owl:Thing\"]}}\n"
    )
}

#[tokio::test]
async fn nesting_depth() {
    let limits = Limits {
        nesting_depth: NestingDepth::try_new(10).expect("valid"),
        ..Limits::default()
    };
    assert_eq!(limit_of(&nested(8), limits).await, None);
    let (kind, _) = limit_of(&nested(9), limits).await.expect("too deep");
    let limit = NestingDepth::try_new(10).expect("valid");
    assert_eq!(kind, LimitKind::NestingDepth { limit });
    assert!(NestingDepth::try_new(0).is_err());
    assert!(NestingDepth::try_new(257).is_err());
}

#[test]
fn the_greatest_depth_fits_a_worker_thread_stack() {
    let limits = Limits {
        nesting_depth: NestingDepth::MAX,
        ..Limits::default()
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .build()
        .expect("runtime");
    let task = runtime.spawn(async move {
        let deepest = NestingDepth::MAX.get() - 2;
        assert_eq!(limit_of(&nested(deepest), limits).await, None);
        assert!(limit_of(&nested(deepest + 1), limits).await.is_some());
        let header = format!("{{\"owlJson\":\"1\",\"ontology\":{}", "[".repeat(100_000));
        assert!(limit_of(&header, limits).await.is_some());
    });
    runtime.block_on(task).expect("no overflow");
}

#[tokio::test]
async fn operands_and_prefixes() {
    let text = "{\"owlJson\":\"1\",\"prefixes\":{\"a\":\"http://a/\",\"owl\":\"http://www.w3.org/2002/07/owl#\",\"b\":\"http://b/\"}}\n{\"DisjointClasses\":[\"a:a\",\"a:b\",\"a:c\"]}\n";
    let with = |operands, prefixes| Limits {
        operands: size(operands),
        prefixes,
        ..Limits::default()
    };
    assert_eq!(limit_of(text, with(3, 2)).await, None);
    let (kind, _) = limit_of(text, with(2, 2)).await.expect("operands");
    assert_eq!(kind, LimitKind::Operands { limit: 2 });
    let (kind, _) = limit_of(text, with(3, 1)).await.expect("prefixes");
    assert_eq!(kind, LimitKind::Prefixes { limit: 1 });
}
