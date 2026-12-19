//! Errors in the outline of a document, and what follows an error.

use owl_json_codec::{DocumentForm, ErrorCode, ReadError, ReadOptions};

use crate::{
    after_header, check, check_line,
    support::{read, read_with, scope},
};

#[tokio::test]
async fn lines() {
    for (line, path) in [
        ("$", "$"),
        ("$ \t", "$"),
        (r#"$["Class"]"#, "$"),
        (r#"$"Class""#, "$"),
        (r#"{$"owlJson":"1"}"#, "$"),
        (r#"{"Class":":A"} ${"Class":":B"}"#, "$"),
    ] {
        check_line(line, "E15", path).await;
    }
    check("{\"owlJson\":\"1\"} {}\n", "E15", 1, "$").await;
    check("\n{\"owlJson\":\"1\"}\n", "E15", 1, "$").await;
    check("{\"owlJson\":\n\"1\"}\n", "E15", 1, "$").await;
}

#[tokio::test]
async fn pretty_documents() {
    for (text, code, path) in [
        (r#"{"owlJson":"1","axioms":[$null]}"#, "E09", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":[$"x"]}"#, "E06", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":[$[]]}"#, "E08", "$.axioms[0]"),
        (r#"{"owlJson":"1","axioms":${}}"#, "E08", "$.axioms"),
        (r#"{"owlJson":"1","axioms":$1}"#, "E09", "$.axioms"),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"},$]}"#,
            "E04",
            "$.axioms[1]",
        ),
        (r#"{"owlJson":"1","axioms":[$,]}"#, "E04", "$.axioms[0]"),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"},{"Class":$"x"}]}"#,
            "E10",
            "$.axioms[1].Class",
        ),
        (
            r#"{"owlJson":"1","axioms":[{"Class":"owl:Thing"}${"Class":"owl:Thing"}]}"#,
            "E04",
            "$",
        ),
        (
            r#"{"owlJson":"1","axioms":[{$"owlJson":"1"}]}"#,
            "E06",
            "$.axioms[0]",
        ),
        (r#"{"owlJson":"1","axioms":[]$"#, "E04", "$"),
        (
            r#"{"owlJson":"1","axioms":[]$,"version":"a:b"}"#,
            "E16",
            "$",
        ),
        (r#"{"owlJson":"1","axioms":[]} ${}"#, "E16", "$"),
        ("{\"owlJson\":\"1\",$\r\"axioms\":[]}", "E02", "$"),
        ("{\"owlJson\":\"1\",\"axioms\":[$\r]}", "E02", "$"),
        (r#"{"owlJson":"1"$"axioms":[]}"#, "E04", "$"),
    ] {
        let at = text.find('$').expect("a marked byte") as u64;
        let text = text.replacen('$', "", 1);
        let error = read(&text).await.expect_err(&text);
        let found = error.document().expect("document error");
        assert_eq!(found.code().as_str(), code, "{text}\n{error}");
        assert_eq!(found.path().to_string(), path, "{text}\n{error}");
        assert_eq!(found.position().offset(), at, "{text}\n{error}");
    }
    let empty = "{\"owlJson\" : \"1\",\n \"\\u0061xioms\" : [ ] } \n\n";
    assert!(read(empty).await.expect("valid").entries.is_empty());
}

#[tokio::test]
async fn a_stated_form_must_match() {
    let lines = ReadOptions::default().with_form(DocumentForm::Lines);
    let pretty = ReadOptions::default().with_form(DocumentForm::Pretty);
    let line_document = b"{\"owlJson\":\"1\"}\n";
    let pretty_document = b"{\"owlJson\":\"1\",\"axioms\":[]}\n";
    read_with(line_document, lines).await.expect("line form");
    read_with(pretty_document, pretty)
        .await
        .expect("pretty form");
    let error = read_with(pretty_document, lines).await.expect_err("E15");
    assert_eq!(error.code(), Some(ErrorCode::E15));
    let error = read_with(line_document, pretty).await.expect_err("E16");
    assert_eq!(error.code(), Some(ErrorCode::E16));
}

#[tokio::test]
async fn a_reader_stops_at_the_first_error() {
    let text = after_header("{\"Class\":\"x\"}\n{\"Class\":\":A\"}");
    let mut reader =
        owl_json_codec::OwlJsonReader::new(text.as_bytes(), scope(), ReadOptions::default());
    assert!(matches!(
        reader.next_axiom().await,
        Err(ReadError::Document(_))
    ));
    assert!(matches!(reader.next_axiom().await, Err(ReadError::Stopped)));
}
