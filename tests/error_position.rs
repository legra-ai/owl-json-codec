//! Every error has its line and byte, and leaves the last event as it was.

mod support;

use owl_json_codec::{Limits, MemoryBudget, OwlJsonReader, ReadError, ReadOptions};
use support::{Trickle, scope};
use tokio::io::AsyncRead;

/// The message of the first error, and the line of the last event before it.
async fn failure(source: impl AsyncRead + Unpin, options: ReadOptions) -> (String, Option<u64>) {
    let mut reader = OwlJsonReader::new(source, scope(), options);
    let mut last = None;
    let error = loop {
        match reader.next_axiom().await {
            Ok(Some(_)) => last = reader.event_position(),
            Ok(None) => panic!("no error"),
            Err(error) => break error,
        }
    };
    let after = reader.event_position();
    if last.is_some() {
        assert_eq!(after, last, "{error}");
    }
    assert!(matches!(reader.next_axiom().await, Err(ReadError::Stopped)));
    assert_eq!(reader.event_position(), after, "{error}");
    (error.to_string(), after.map(|it| it.line().get()))
}

/// The error is at the `§` of `marked`, on the line that has it, however the
/// document is delivered.
async fn fails(marked: &str, code: &str, event: Option<u64>) {
    let at = marked.find('§').expect("a mark");
    let line = 1 + marked[..at].matches('\n').count();
    let document = marked.replace('§', "");
    let frugal = ReadOptions::default()
        .with_memory_budget(MemoryBudget::new(512))
        .expect("a budget");
    for options in [ReadOptions::default(), frugal] {
        for (message, last) in [
            failure(document.as_bytes(), options).await,
            failure(Trickle::new(document.as_bytes()), options).await,
        ] {
            let place = format!("{code} at line {line}, byte {at}, ");
            assert!(message.starts_with(&place), "{message}\nnot {place}");
            assert_eq!(last, event, "{message}");
        }
    }
}

#[tokio::test]
async fn errors_among_the_axioms_of_the_pretty_form() {
    let start = "{\n\"owlJson\": \"1\",\n\"axioms\": [\n";
    for (rest, code, event) in [
        ("§null]}", "E09", 1),
        ("\n{\"Class\": §\"x\"}]}", "E10", 1),
        (
            "{\"Class\": \"owl:Thing\"},\n{\n\"Class\":\n§\"x\"}]}",
            "E10",
            4,
        ),
        ("{\"Class\": \"owl:Thing\"},\n\n§]}", "E04", 4),
        ("{\"Class\": \"owl:Thing\"}\n\n§{}]}", "E04", 4),
        (
            "\n{\"Class\": \"owl:Thing\"}\n]\n§,\"version\": \"a:b\"}",
            "E16",
            5,
        ),
        ("\n{\"Class\": \"owl:Thing\"}\n]}\n\n §x", "E16", 5),
        ("\n\n{\"Class\": \"owl:Thing\"}\n§", "E04", 6),
        (
            "{\"Class\": \"owl:Thing\"}\r\n,\r\n{\"Class\": \"a§\r\n\"}]}",
            "E04",
            4,
        ),
    ] {
        fails(&format!("{start}{rest}"), code, Some(event)).await;
    }
}

#[tokio::test]
async fn errors_in_the_line_form_and_in_a_header() {
    let start = "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\"}\n";
    for (rest, code) in [
        ("{\"Class\":§\"x\"}\n", "E10"),
        ("§\n", "E15"),
        // The axiom was read, but its line has no end.
        ("{\"Class\":\"owl:Nothing\"}§", "E02"),
    ] {
        fails(&format!("{start}{rest}"), code, Some(2)).await;
    }
    // Without a valid header there is no event.
    for (document, code) in [
        ("{\"owlJson\":\"1\"} §{}\n", "E15"),
        (
            "\n{\n\"owlJson\": \"1\",\n§\"x\": \"y\",\n\"axioms\": []}",
            "E05",
        ),
        ("\n §[]", "E01"),
    ] {
        fails(document, code, None).await;
    }
}

/// Far from the start, and with parts that are longer than the buffer.
#[tokio::test]
async fn errors_far_into_a_document() {
    let long = "a text ".repeat(4000);
    let long = format!(
        "{{\"AnnotationAssertion\":[\"rdfs:label\",\n\"<urn:a>\",{{\"Literal\":[\"{long}\"]}}]}}"
    );
    let short = "\n{\"Class\":\"owl:Thing\"},\n".repeat(900);
    fails(
        &format!(
            "{{\"owlJson\":\"1\",\n\"axioms\":[{short}{long},{short}{long},\n{{\"Class\":§1}}]}}"
        ),
        "E09",
        // The last of the long axioms, two lines for each short one before it.
        Some(2 + 2 * 1800 + 1),
    )
    .await;
}

#[tokio::test]
async fn an_axiom_that_is_too_long() {
    let limits = Limits {
        line_bytes: std::num::NonZeroUsize::new(40).expect("a limit"),
        ..Limits::default()
    };
    let options = ReadOptions::default().with_limits(limits);
    let start = "{\"owlJson\":\"1\",\n\"axioms\":[\n{\"Class\":\"owl:Thing\"},\n";
    let document = format!("{start}{{\"Class\":\n\"<urn:{}>\"}}]}}", "x".repeat(50));
    for (message, last) in [
        failure(document.as_bytes(), options).await,
        failure(Trickle::new(document.as_bytes()), options).await,
    ] {
        let place = format!("E24 at line 5, byte {}, ", start.len() + 40);
        assert!(message.starts_with(&place), "{message}\nnot {place}");
        assert_eq!(last, Some(3));
    }
}

/// A source that fails, after some axioms.
#[tokio::test]
async fn a_failed_source_leaves_the_last_event() {
    let document = "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\"}\n{\"Cl";
    let source = tokio::io::AsyncReadExt::chain(document.as_bytes(), Broken);
    let (message, last) = failure(source, ReadOptions::default()).await;
    assert_eq!(message, "reading the OWL/JSON source failed");
    assert_eq!(last, Some(2));
}

struct Broken;

impl AsyncRead for Broken {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
        _: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Err(std::io::ErrorKind::BrokenPipe.into()))
    }
}
