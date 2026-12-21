//! Every error code, with its position and JSON path.

#[path = "../support/mod.rs"]
mod support;

mod axioms;
mod documents;
mod headers;
mod order;

use support::read;

/// A header line, then `line` as line 2.
pub(crate) fn after_header(line: &str) -> String {
    format!("{{\"owlJson\":\"1\",\"prefixes\":{{\"\":\"http://e/\"}}}}\n{line}\n")
}

pub(crate) async fn check(text: &str, code: &str, line: u64, path: &str) {
    let error = read(text).await.expect_err(text);
    let found = error.document().expect("a document error");
    assert_eq!(found.code().as_str(), code, "{text}\n{error}");
    assert_eq!(found.path().to_string(), path, "{text}\n{error}");
    let position = found.position();
    assert_eq!(
        position.line().map(u64::from),
        Some(line),
        "{text}\n{error}"
    );
}

/// Check an axiom line. `$` marks the byte the error must point at.
pub(crate) async fn check_line(marked: &str, code: &str, path: &str) {
    let at = marked.find('$').expect("a marked byte");
    let line = marked.replacen('$', "", 1);
    let text = after_header(&line);
    check(&text, code, 2, path).await;
    let error = read(&text).await.expect_err(&text);
    let offset = error
        .document()
        .expect("document error")
        .position()
        .offset();
    let start = text.find('\n').expect("header line") + 1;
    assert_eq!(offset, (start + at) as u64, "{marked}\n{error}");
}
