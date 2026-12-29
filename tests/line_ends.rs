//! A carriage return is whitespace, as in all JSON, and only a line feed ends
//! a line.

mod support;

use owl_json_codec::{DocumentForm, GraphHandling, OwlJsonReader, ReadOptions};
use support::{Document, files, name, read, read_with, scope, write};

const HEADER: &str = "{\"owlJson\":\"1\"}";
const THING: &str = "{\"Class\":\"owl:Thing\"}";
const NOTHING: &str = "{\"Class\":\"owl:Nothing\"}";

async fn read_any(text: &str) -> Document {
    let options = ReadOptions::default().with_graphs(GraphHandling::Preserve);
    read_with(text.as_bytes(), options)
        .await
        .unwrap_or_else(|error| panic!("{text:?}: {error}"))
}

/// The error in `marked` has this code, and is at the byte of its `§`.
async fn fails(marked: &str, code: &str) {
    let at = marked.find('§').expect("a mark") as u64;
    let error = read(&marked.replace('§', "")).await.expect_err(marked);
    let found = error.document().expect("a document error");
    assert_eq!(found.code().as_str(), code, "{marked:?}: {error}");
    assert_eq!(found.position().byte_offset(), at, "{marked:?}: {error}");
}

/// Git writes such files on Windows.
#[tokio::test]
async fn every_example_can_have_windows_line_ends() {
    for path in files("examples") {
        let text = std::fs::read_to_string(&path).expect("an example");
        let unix = text.replace("\r\n", "\n");
        let windows = unix.replace('\n', "\r\n");
        let expected = read_any(&unix).await;
        assert_eq!(read_any(&windows).await, expected, "{}", name(&path));
    }
}

#[tokio::test]
async fn a_line_can_end_in_both_ways_in_one_document() {
    for text in [
        format!("{HEADER}\r\n{THING}\n{NOTHING}\r\n"),
        format!("{HEADER}\n{THING}\r\n{NOTHING}\n"),
    ] {
        assert_eq!(read_any(&text).await.entries.len(), 2, "{text:?}");
    }
}

#[tokio::test]
async fn a_carriage_return_can_stand_between_any_tokens() {
    for (text, entries) in [
        ("\r{\r\"owlJson\"\r:\r\"1\"\r}\r\n", 0),
        (
            "{\"owlJson\":\"1\"}\n\r{\r\"SubClassOf\"\r:\r[\r\"owl:Nothing\"\r,\r\"owl:Thing\"\r]\r}\r\r\n",
            1,
        ),
        (
            "\r{\r\"owlJson\"\r:\"1\"\r,\r\"axioms\"\r:\r[\r{\"Class\":\"owl:Thing\"}\r,\r{\"Class\":\r\"owl:Nothing\"}\r]\r}\r",
            2,
        ),
    ] {
        assert_eq!(read_any(text).await.entries.len(), entries, "{text:?}");
    }
}

/// Lines count by their line feeds, so a position is the same as an editor
/// shows for such a file.
#[tokio::test]
async fn a_line_is_counted_once() {
    let text = format!("{HEADER}\r\n{THING}\r\n");
    let mut reader = OwlJsonReader::new(text.as_bytes(), scope(), ReadOptions::default());
    reader.next_axiom().await.expect("valid");
    let position = reader.event_position().expect("an axiom");
    assert_eq!((position.byte_offset(), position.line().get()), (17, 2));
}

#[tokio::test]
async fn a_carriage_return_alone_ends_no_line() {
    // Two values on one line.
    fails(&format!("{HEADER}\r§{THING}\n"), "E15").await;
    fails(&format!("{HEADER}\n{THING}\r§{NOTHING}\n"), "E15").await;
    // A line without its line feed.
    fails(&format!("{HEADER}\r§"), "E02").await;
    fails(&format!("{HEADER}\r\n{THING}\r§"), "E02").await;
}

#[tokio::test]
async fn an_empty_line_stays_an_error() {
    fails(&format!("{HEADER}\r\n§\r\n{THING}\r\n"), "E15").await;
    fails(&format!("{HEADER}\r\n{THING}\r\n§\r\n"), "E15").await;
    fails(&format!("\r§\n{HEADER}\r\n"), "E15").await;
}

#[tokio::test]
async fn a_string_has_no_bare_carriage_return() {
    fails(
        "{\"owlJson\":\"1\"}\r\n{\"Class\":\"owl:§\rThing\"}\r\n",
        "E04",
    )
    .await;
    fails("{\"owlJson\":\"1\",\"axioms\":[{\"§\r\":\"\"}]}", "E04").await;
}

#[tokio::test]
async fn a_writer_ends_its_lines_with_a_line_feed() {
    let text = format!("{HEADER}\r\n{THING}\r\n{NOTHING}\r\n");
    let document = read_any(&text).await;
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let written = write(&document, form).await.expect("writable");
        assert!(!written.contains('\r'), "{written:?}");
        assert!(written.ends_with('\n'), "{written:?}");
    }
}
