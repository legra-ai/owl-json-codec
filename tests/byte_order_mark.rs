//! A byte order mark at the start of a document is not a part of it.

mod support;

use std::{
    pin::pin,
    task::{Context, Poll, Waker},
};

use owl_json_codec::{DocumentForm, ErrorCode, OwlJsonReader, ReadOptions};
use support::{Document, Trickle, read, scope, write};

const MARK: &str = "\u{FEFF}";
const LINES: &str = "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\"}\n";
const PRETTY: &str = "{\"owlJson\":\"1\",\n\"axioms\":[{\"Class\":\"owl:Thing\"}]}\n";

/// The code and the byte of the error in `document`, which must not depend on
/// how its bytes arrive.
async fn failure(document: &[u8]) -> (ErrorCode, u64) {
    let whole = support::read_with(document, ReadOptions::default()).await;
    let mut reader = OwlJsonReader::new(Trickle::new(document), scope(), ReadOptions::default());
    let divided = loop {
        match reader.next_axiom().await {
            Ok(Some(_)) => {}
            Ok(None) => panic!("no error in {document:?}"),
            Err(error) => break error,
        }
    };
    let [whole, divided] = [whole.expect_err("an error"), divided].map(|error| {
        let at = error.document().expect("a document error").position();
        (error.code().expect("a code"), at.byte_offset())
    });
    assert_eq!(whole, divided, "{document:?}");
    whole
}

/// Poll once and drop the call, until there is a result.
fn read_dropping(document: &str) -> (usize, u64) {
    let mut reader = OwlJsonReader::new(
        Trickle::new(document.as_bytes()),
        scope(),
        ReadOptions::default(),
    );
    let mut context = Context::from_waker(Waker::noop());
    let mut axioms = 0;
    loop {
        match pin!(reader.next_axiom()).poll(&mut context) {
            Poll::Pending => {}
            Poll::Ready(Ok(Some(_))) => axioms += 1,
            Poll::Ready(Ok(None)) => return (axioms, 0),
            Poll::Ready(Err(error)) => {
                let at = error.document().expect("a document error").position();
                return (axioms, at.byte_offset());
            }
        }
    }
}

#[tokio::test]
async fn a_mark_at_the_start_is_skipped() {
    for document in [LINES, PRETTY, "\n {\"owlJson\":\"1\",\"axioms\":[]}"] {
        let same = |found: &Document, expected: &Document| {
            assert_eq!(found.header, expected.header, "{document:?}");
            assert_eq!(found.entries, expected.entries, "{document:?}");
        };
        let expected = read(document).await.expect("valid");
        let marked = format!("{MARK}{document}");
        same(&read(&marked).await.expect("valid"), &expected);
        assert_eq!(read_dropping(&marked), read_dropping(document));
    }
}

#[tokio::test]
async fn it_counts_in_positions() {
    let marked = format!("{MARK}{LINES}");
    let mut reader = OwlJsonReader::new(marked.as_bytes(), scope(), ReadOptions::default());
    reader.header().await.expect("valid");
    reader.next_axiom().await.expect("valid");
    let position = reader.event_position().expect("an event");
    assert_eq!((position.byte_offset(), position.line().get()), (19, 2));

    let wrong = "{\"owlJson\":\"1\"}\n{\"Class\":\"x\"}\n";
    let (code, at) = failure(wrong.as_bytes()).await;
    let marked = failure(format!("{MARK}{wrong}").as_bytes()).await;
    assert_eq!(marked, (code, at + 3));
}

#[tokio::test]
async fn a_mark_elsewhere_is_an_error() {
    for marked in [
        "\u{FEFF}§\u{FEFF}{\"owlJson\":\"1\"}\n",
        " §\u{FEFF}{\"owlJson\":\"1\"}\n",
        "{§\u{FEFF}\"owlJson\":\"1\"}\n",
        "{\"owlJson\":§\u{FEFF}\"1\"}\n",
        "{\"owlJson\":\"1\"}§\u{FEFF}\n",
        "{\"owlJson\":\"1\"}\n§\u{FEFF}{\"Class\":\"owl:Thing\"}\n",
        "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\"}\n§\u{FEFF}",
        "{\"owlJson\":\"1\",\"axioms\":§\u{FEFF}[]}",
        "{\"owlJson\":\"1\",\"axioms\":[§\u{FEFF}{\"Class\":\"owl:Thing\"}]}",
        "{\"owlJson\":\"1\",\"axioms\":[{\"Class\":\"owl:Thing\"}§\u{FEFF}]}",
        "{\"owlJson\":\"1\",\"axioms\":[]§\u{FEFF}}",
        "{\"owlJson\":\"1\",\"axioms\":[]}§\u{FEFF}",
    ] {
        let at = marked.find('§').expect("a mark") as u64;
        let document = marked.replace('§', "");
        assert_eq!(
            failure(document.as_bytes()).await,
            (ErrorCode::E02, at),
            "{marked:?}"
        );
        assert_eq!(read_dropping(&document).1, at, "{marked:?}");
    }
}

#[tokio::test]
async fn a_mark_in_a_string_is_a_character() {
    let document = "{\"owlJson\":\"1\"}\n{\"AnnotationAssertion\":[\"rdfs:label\",\"<urn:a:b>\",{\"Literal\":[\"\u{FEFF}x\"]}]}\n";
    let document = read(document).await.expect("valid");
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let text = write(&document, form).await.expect("written");
        assert!(text.contains("\u{FEFF}x"), "{text:?}");
        assert!(!text.starts_with(MARK), "a writer writes no mark");
    }
}

#[tokio::test]
async fn a_mark_alone_is_an_empty_document() {
    assert_eq!(failure(MARK.as_bytes()).await, (ErrorCode::E01, 3));
}

#[tokio::test]
async fn a_part_of_a_mark_is_invalid_utf_8() {
    for start in [&b"\xEF"[..], b"\xEF\xBB"] {
        assert_eq!(failure(start).await, (ErrorCode::E02, 0));
        assert_eq!(
            failure(&[start, LINES.as_bytes()].concat()).await,
            (ErrorCode::E02, 0)
        );
    }
}
