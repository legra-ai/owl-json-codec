//! Dropping a pending future at any point loses nothing.

mod support;

use std::{
    pin::{Pin, pin},
    task::{Context, Poll, Waker},
};

use iri_rfc3987::Iri;
use owl_json_codec::{
    DocumentForm, GraphHandling, Header, OwlJsonReader, OwlJsonWriter, ReadError, ReadOptions,
    WriteError,
};
use owl_structural_model::{
    AnnotationSubject, AnnotationValue, Axiom, Entity, EntityKind, OwlLiteral,
};
use sort_governor::{SortSpec, SorterError};
use support::{Document, Trickle, canonical::Sorter, read_from, scope};
use tokio::io::AsyncWrite;

/// Poll `future` once, then drop it.
fn poll_once<T>(future: impl Future<Output = T>) -> Poll<T> {
    pin!(future).poll(&mut Context::from_waker(Waker::noop()))
}

fn options() -> ReadOptions {
    ReadOptions::default().with_graphs(GraphHandling::Flatten)
}

/// Read a source that waits before every byte, and drop every future that
/// has to wait. `header` also asks for the header first.
fn read_dropping(text: &str, header: bool) -> Result<Document, ReadError> {
    let mut reader = OwlJsonReader::new(Trickle::new(text.as_bytes()), scope(), options());
    if header {
        while poll_once(reader.header())
            .map(|found| found.map(drop))?
            .is_pending()
        {
            assert_eq!(reader.form(), None);
        }
    }
    let mut entries = Vec::new();
    loop {
        match poll_once(reader.next_axiom())? {
            Poll::Pending => {}
            Poll::Ready(Some(entry)) => entries.push(entry),
            Poll::Ready(None) => break,
        }
    }
    let Poll::Ready(found) = poll_once(reader.header()) else {
        panic!("the header is known");
    };
    Ok(Document {
        header: found?.clone(),
        entries,
        notices: reader.notices().to_vec(),
    })
}

const DOCUMENTS: [&str; 9] = [
    "{\"owlJson\":\"1\",\"extensions\":[\"graph\"],\"prefixes\":{\"\":\"urn:e:\"}} \n{\"Class\":\":A\",\"graph\":\":g\"}\n{\"SubClassOf\":[\":A\",\":B\"]}\n",
    " {\"owlJson\":\"1\", \"prefixes\":{\"\":\"urn:e:\"} , \"axioms\" : [ {\"Class\":\":A\"} , {\"Class\":\":B\"} ] } \n",
    "{\"owlJson\":\"1\"}\n",
    // Invalid at every stage.
    "{\"owlJson\":\"1\"} {}\n",
    "{\"owlJson\":\"1\"}",
    "{\"owlJson\":\"1\"}\n{\"Class\":\"x\"}\n",
    "{\"owlJson\":\"1\"}\n{\"Class\":\"owl:Thing\"}",
    "{\"owlJson\":\"1\",\"axioms\":null}",
    "{\"owlJson\":\"1\",\"axioms\":[{\"Class\":\"owl:Thing\"},]}",
];

#[tokio::test]
async fn a_reader_whose_futures_are_dropped_reads_the_same() {
    for text in DOCUMENTS {
        let whole = read_from(text.as_bytes(), options()).await;
        for header in [false, true] {
            let dropped = read_dropping(text, header);
            assert_eq!(format!("{whole:?}"), format!("{dropped:?}"), "{text}");
        }
    }
}

/// Waits before each write, and then takes a few bytes.
#[derive(Default)]
struct Reluctant {
    taken: Vec<u8>,
    ready: bool,
}

impl Reluctant {
    fn is_ready(&mut self) -> bool {
        self.ready = !self.ready;
        !self.ready
    }
}

impl AsyncWrite for Reluctant {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        if !self.is_ready() {
            context.waker().wake_by_ref();
            return Poll::Pending;
        }
        let count = bytes.len().min(1000);
        self.taken.extend_from_slice(&bytes[..count]);
        Poll::Ready(Ok(count))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// Labels that together are larger than the writer's buffer.
fn axioms() -> Vec<Axiom> {
    (0..300)
        .map(|index| {
            let text = format!("{index}{}", "x".repeat(700));
            let value = AnnotationValue::Literal(OwlLiteral::string(text));
            let property = Iri::known("http://www.w3.org/2000/01/rdf-schema#label");
            let subject = AnnotationSubject::Iri(Iri::known("urn:e:a"));
            Axiom::annotation_assertion(property, subject, value)
        })
        .collect()
}

#[tokio::test]
async fn a_writer_whose_futures_are_dropped_writes_each_axiom_once() {
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let mut whole = OwlJsonWriter::new(Vec::new(), form);
        let mut dropped = OwlJsonWriter::new(Reluctant::default(), form);
        let header = Header::default();
        whole.write_header(&header).await.expect("a header");
        assert!(poll_once(dropped.write_header(&header)).is_ready());
        let mut waited = 0;
        for axiom in axioms() {
            whole.write_axiom(&axiom).await.expect("an axiom");
            while poll_once(dropped.write_axiom(&axiom))
                .map(Result::unwrap)
                .is_pending()
            {
                waited += 1;
            }
        }
        assert!(waited > 100, "{waited}");
        let whole = whole.finish().await.expect("a document");
        let dropped = dropped.finish().await.expect("a document");
        assert!(dropped.taken == whole, "{form:?}");
    }
}

/// Dropping a push while the sort writes to disk may lose lines, so the sort
/// refuses to go on. A canonical document is complete or an error.
#[tokio::test]
async fn a_canonical_writer_never_gives_part_of_a_document() {
    let sorter = Sorter::new();
    let failed = |error: WriteError| matches!(error, WriteError::Sort(SorterError::SessionFailed));
    let long = "x".repeat(1 << 18);
    let axiom = |index: usize| {
        let iri = Iri::parse_owned(format!("urn:e:{index}{long}")).expect("an IRI");
        Axiom::declaration(Entity::new(EntityKind::Class, iri))
    };
    for pushes_again in [false, true] {
        let mut writer = sorter.writer(&Header::default(), SortSpec::new(0, 0)).await;
        let dropped =
            (0..10_000).find(|&index| poll_once(writer.push_axiom(&axiom(index))).is_pending());
        let dropped = dropped.expect("the sort writes to disk");
        assert!(dropped > 0);
        if pushes_again {
            let next = writer.push_axiom(&axiom(dropped)).await;
            assert!(next.is_err_and(failed));
        }
        assert!(writer.finish(Vec::new()).await.is_err_and(failed));
    }
}
