//! Where each event starts, whatever the reads of the source.

mod support;

use std::{
    pin::Pin,
    task::{Context, Poll},
};

use owl_json_codec::{
    DocumentPosition, GraphHandling, MemoryBudget, OwlJsonReader, ReadError, ReadOptions,
};
use support::{files, name, scope};
use tokio::io::{AsyncRead, ReadBuf};

/// Delivers at most `size` bytes per read.
struct Pieces<'a> {
    rest: &'a [u8],
    size: usize,
}

impl AsyncRead for Pieces<'_> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let count = self.size.min(self.rest.len()).min(buffer.remaining());
        let (now, rest) = self.rest.split_at(count);
        buffer.put_slice(now);
        self.rest = rest;
        Poll::Ready(Ok(()))
    }
}

fn reader(document: &str, size: usize, budget: usize) -> OwlJsonReader<Pieces<'_>> {
    let options = ReadOptions::default()
        .with_graphs(GraphHandling::Preserve)
        .with_memory_budget(MemoryBudget::new(budget))
        .expect("a budget");
    let rest = document.as_bytes();
    OwlJsonReader::new(Pieces { rest, size }, scope(), options)
}

/// The place of the header and of every axiom, asked for after each `step`th
/// of them. Asking twice makes no difference.
async fn positions(
    mut reader: OwlJsonReader<Pieces<'_>>,
    step: usize,
) -> Result<Vec<DocumentPosition>, ReadError> {
    assert_eq!(reader.event_position(), None);
    reader.header().await?;
    let mut positions = Vec::new();
    let mut events = 0;
    loop {
        if events % step == 0 {
            let position = reader.event_position().expect("an event");
            assert_eq!(reader.event_position(), Some(position));
            positions.push(position);
        }
        if reader.next_axiom().await?.is_none() {
            break;
        }
        events += 1;
    }
    if step == 1 {
        assert_eq!(reader.event_position(), positions.last().copied());
    }
    Ok(positions)
}

/// The places of the events of `document`, however it is delivered.
async fn same_positions(document: &str) -> Vec<DocumentPosition> {
    let whole = positions(reader(document, usize::MAX, 1 << 20), 1).await;
    let whole = whole.expect("a valid document");
    for budget in [512, 1 << 20] {
        for size in [1, 7, 64, usize::MAX] {
            let seen = positions(reader(document, size, budget), 1).await;
            assert_eq!(seen.expect("valid"), whole, "reads of {size}");
            let thirds: Vec<_> = whole.iter().copied().step_by(3).collect();
            let seen = positions(reader(document, size, budget), 3).await;
            assert_eq!(seen.expect("valid"), thirds, "reads of {size}");
        }
    }
    whole
}

/// Checks that an event starts at every `§` of `marked`, and no other does.
async fn start_at_marks(marked: &str) {
    let mut expected = Vec::new();
    let mut document = String::new();
    for (index, piece) in marked.split('§').enumerate() {
        if index > 0 {
            expected.push(DocumentPosition::START.after(document.as_bytes()));
        }
        document.push_str(piece);
    }
    assert_eq!(same_positions(&document).await, expected, "{document}");
}

#[tokio::test]
async fn an_event_starts_at_its_opening_brace() {
    start_at_marks(
        "§{\"owlJson\":\"1\",\"prefixes\":{\"\":\"urn:é#\"}} \n\
         §{\"SubClassOf\":[\":A\",{\"ObjectUnionOf\":[\":B\",\":C\"]}]}\n\
         \t §{\"SubClassOf\":[\":A\",\":é\"]} \n§{\"SubClassOf\":[\":B\",\":C\"]}\n",
    )
    .await;
    start_at_marks(
        "\n \n§{\n \"owlJson\": \"1\",\n \"prefixes\": {\"\": \"urn:é#\"},\n \"axioms\"\n: [\n\n\
         §{\"SubClassOf\": [\n\":A\", {\"ObjectUnionOf\": [\":B\",\n\":C\"]}]},§{\"SubClassOf\"\n\
         : [\":A\", \":é\"]}\n , \n  §{\"SubClassOf\": [\":B\", \":C\"]}\n]\n}\n",
    )
    .await;
    // The header is the first event, also without axioms.
    start_at_marks("§{\"owlJson\":\"1\"}\n").await;
    start_at_marks("§{\"owlJson\":\"1\",\"axioms\":[]}").await;
}

/// An axiom is a line, or in the pretty form an object two levels deep.
#[tokio::test]
async fn every_construct_has_its_place() {
    let files = files("examples");
    assert!(files.iter().any(|path| name(path) == "primer.owj"));
    for path in files {
        let document = std::fs::read_to_string(&path).expect("an example");
        let mut expected = vec![DocumentPosition::START];
        if name(&path).ends_with(".owjl") {
            let ends = document.match_indices('\n').map(|(at, _)| at + 1);
            expected.extend(
                ends.filter(|&at| at < document.len())
                    .map(|at| DocumentPosition::START.after(&document.as_bytes()[..at])),
            );
        } else {
            let axioms = document.find("\"axioms\"").expect("axioms");
            let (mut depth, mut is_text, mut is_escaped) = (0, false, false);
            for (at, byte) in document.bytes().enumerate().skip(axioms + 8) {
                match byte {
                    _ if is_escaped => is_escaped = false,
                    b'\\' => is_escaped = true,
                    b'"' => is_text = !is_text,
                    _ if is_text => {}
                    b'[' | b'{' => {
                        if (depth, byte) == (1, b'{') {
                            let before = &document.as_bytes()[..at];
                            expected.push(DocumentPosition::START.after(before));
                        }
                        depth += 1;
                    }
                    b']' | b'}' => depth -= 1,
                    _ => {}
                }
            }
        }
        assert_eq!(same_positions(&document).await, expected, "{path:?}");
    }
}

/// Events that start in, before and behind an input buffer, with a literal
/// that is longer than several of them.
#[tokio::test]
async fn long_and_short_events() {
    let long = "a text ".repeat(4000);
    let axiom = "§{\"SubClassOf\":[\"owl:Nothing\",\"owl:Thing\"]}";
    let long = format!(
        "§{{\"AnnotationAssertion\":[\"rdfs:label\",\"<urn:a>\",{{\"Literal\":[\"{long}\"]}}]}}"
    );
    let lines = format!("{axiom}\n").repeat(400);
    start_at_marks(&format!("§{{\"owlJson\":\"1\"}}\n{lines}{long}\n{lines}")).await;
    let elements = format!("{axiom}\n,").repeat(400);
    let document =
        format!("§{{\"owlJson\":\"1\",\"axioms\":[{elements}{long},\n{elements}{axiom}]}}");
    start_at_marks(&document).await;
}

#[tokio::test]
async fn a_reader_that_failed_keeps_its_last_event() {
    let document = "{\"owlJson\":\"1\"}\n{\"SubClassOf\":[\"owl:Nothing\",\"owl:Thing\"]}\n{}\n";
    let mut reader = reader(document, 7, 512);
    assert!(reader.next_axiom().await.expect("an axiom").is_some());
    assert_eq!(reader.event_position().expect("an event").line().get(), 2);
    assert!(reader.next_axiom().await.is_err());
    assert_eq!(reader.event_position().expect("an event").line().get(), 2);
}

/// A dropped call loses nothing, so the last event is still known.
#[tokio::test]
async fn a_dropped_call_changes_nothing() {
    let document = "{\"owlJson\":\"1\"}\n{\"SubClassOf\":[\"owl:Nothing\",\"owl:Thing\"]}\n";
    let (mut sender, source) = tokio::io::duplex(1 << 10);
    let mut reader = OwlJsonReader::new(source, scope(), ReadOptions::default());
    let write = |text: &'static str| text.as_bytes();
    use tokio::io::AsyncWriteExt;
    let mut context = Context::from_waker(std::task::Waker::noop());
    let mut sent = 0;
    for (length, line) in [
        (8, None),
        (15, None),
        (20, Some(1)),
        (document.len(), Some(1)),
    ] {
        sender
            .write_all(write(&document[sent..length]))
            .await
            .expect("room");
        sent = length;
        let is_ready = std::pin::pin!(reader.next_axiom())
            .poll(&mut context)
            .is_ready();
        let expected = if is_ready { Some(2) } else { line };
        let position = reader.event_position();
        assert_eq!(
            position.map(|it| it.line().get()),
            expected,
            "{length} bytes"
        );
    }
    assert_eq!(reader.event_position().expect("an event").line().get(), 2);
}
