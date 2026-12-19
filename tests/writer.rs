//! What the writer writes, rejects, and leaves behind.

mod support;

use std::{
    pin::Pin,
    task::{Context, Poll},
};

use iri_rfc3987::Iri;
use owl_json_codec::{
    AxiomEntry, AxiomGraph, DocumentForm, ErrorCode, Header, OwlJsonWriter, WriteError,
};
use owl_structural_model::{
    Axiom, BlankNodeId, ClassExpression, DataRange, Entity, Individual, OntologyId,
};
use support::{files, name, read, read_graphs, write};
use tokio::io::AsyncWrite;

fn class(local: &str) -> Axiom {
    Axiom::declaration(Entity::class(Iri::known(&format!("http://e/{local}"))))
}

fn assertion(scope: &str, label: &str) -> Axiom {
    let node = BlankNodeId::try_new(Iri::known(scope), label.to_owned()).expect("a label");
    Axiom::class_assertion(ClassExpression::thing(), Individual::anonymous(node))
}

/// Writing back an example in line form gives the same bytes: the writer
/// keeps order, prefixes and locations.
#[tokio::test]
async fn the_line_examples_are_written_back_unchanged() {
    for path in files("examples") {
        let name = name(&path);
        let text = std::fs::read_to_string(&path).expect("example");
        let document = read_graphs(&text).await.expect("valid");
        for form in [DocumentForm::Lines, DocumentForm::Pretty] {
            let written = write(&document, form).await.expect("writable");
            let again = read_graphs(&written).await.expect("valid");
            assert_eq!(again, document, "{name}");
        }
        if name == "primer.owjl" || name == "import-locations.owjl" {
            let written = write(&document, DocumentForm::Lines)
                .await
                .expect("writable");
            assert_eq!(written, text, "{name}");
        }
    }
}

#[tokio::test]
async fn the_pretty_form_is_laid_out_for_people() {
    let text = r#"{"owlJson":"1","prefixes":{"":"http://e/"},"ontology":"<http://e>"}
{"Class":":A"}
{"SubClassOf":[":A",{"ObjectSomeValuesFrom":[":aPropertyWithALongName",":AClassWithALongNameToo"]}]}
"#;
    let document = read(text).await.expect("valid");
    let written = write(&document, DocumentForm::Pretty)
        .await
        .expect("writable");
    let expected = r#"{
  "owlJson": "1",
  "prefixes": {"": "http://e/"},
  "ontology": "<http://e>",
  "axioms": [
    {"Class": ":A"},
    {"SubClassOf": [
      ":A",
      {"ObjectSomeValuesFrom": [":aPropertyWithALongName", ":AClassWithALongNameToo"]}
    ]}
  ]
}
"#;
    assert_eq!(written, expected);
    let empty = read("{\"owlJson\":\"1\"}\n").await.expect("valid");
    let written = write(&empty, DocumentForm::Pretty).await.expect("writable");
    assert_eq!(written, "{\n  \"owlJson\": \"1\",\n  \"axioms\": []\n}\n");
}

#[tokio::test]
async fn the_header_comes_once_and_first() {
    let mut writer = OwlJsonWriter::new(Vec::new(), DocumentForm::Lines);
    let error = writer.write_axiom(&class("A")).await.expect_err("order");
    assert!(matches!(error, WriteError::Order));
    writer
        .write_header(&Header::default())
        .await
        .expect("header");
    let error = writer
        .write_header(&Header::default())
        .await
        .expect_err("order");
    assert!(matches!(error, WriteError::Order));
    let unused = OwlJsonWriter::new(Vec::new(), DocumentForm::Pretty);
    assert!(matches!(unused.finish().await, Err(WriteError::Order)));
}

/// A rejected value leaves no trace, and the writer goes on.
#[tokio::test]
async fn values_without_an_owl_json_form_are_rejected() {
    let binary = |range| {
        let properties = vec![Iri::known("http://e/p"), Iri::known("http://e/q")];
        let class = ClassExpression::DataSomeValuesFrom {
            properties: owl_structural_model::OperandList::try_new(properties).expect("two"),
            range,
        };
        Axiom::sub_class_of(class, ClassExpression::thing())
    };
    let literal = owl_structural_model::OwlLiteral::string("x");
    let one_of = DataRange::data_one_of(vec![literal]).expect("one");
    let graph = AxiomGraph::Named(Iri::known("urn:g"));
    let cases = [
        (class("A").into(), None),
        (binary(one_of).into(), Some(ErrorCode::E25)),
        (
            binary(DataRange::datatype(Iri::known("http://e/d"))).into(),
            Some(ErrorCode::E25),
        ),
        (assertion("urn:s", "a b").into(), Some(ErrorCode::E14)),
        (AxiomEntry::new(class("A"), graph), Some(ErrorCode::E20)),
        (class("B").into(), None),
    ];
    for form in [DocumentForm::Lines, DocumentForm::Pretty] {
        let mut writer = OwlJsonWriter::new(Vec::new(), form);
        writer
            .write_header(&Header::default())
            .await
            .expect("header");
        for (entry, code) in &cases {
            let result = writer.write_entry(entry).await;
            assert_eq!(result.err().and_then(|error| error.code()), *code);
        }
        let text = String::from_utf8(writer.finish().await.expect("finish")).expect("UTF-8");
        let document = read(&text).await.expect("valid");
        assert_eq!(document.entries, [class("A").into(), class("B").into()]);
    }
}

#[tokio::test]
async fn anonymous_individuals_of_two_documents_are_not_mixed() {
    let mut writer = OwlJsonWriter::new(Vec::new(), DocumentForm::Lines);
    writer
        .write_header(&Header::default())
        .await
        .expect("header");
    writer
        .write_axiom(&assertion("urn:one", "a"))
        .await
        .expect("first");
    writer
        .write_axiom(&assertion("urn:one", "b"))
        .await
        .expect("same");
    let error = writer
        .write_axiom(&assertion("urn:two", "a"))
        .await
        .expect_err("another document");
    assert!(matches!(error, WriteError::SeveralScopes(_)));
}

/// Takes one byte per write, is pending before each, and fails after `room`.
struct Slow {
    taken: Vec<u8>,
    room: usize,
    ready: bool,
    flushed: bool,
}

impl Slow {
    fn new(room: usize) -> Self {
        Self {
            taken: Vec::new(),
            room,
            ready: false,
            flushed: false,
        }
    }
}

impl AsyncWrite for Slow {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        self.ready = !self.ready;
        if self.ready {
            context.waker().wake_by_ref();
            return Poll::Pending;
        }
        if self.taken.len() == self.room {
            return Poll::Ready(Err(std::io::ErrorKind::StorageFull.into()));
        }
        self.taken.push(bytes[0]);
        self.flushed = false;
        Poll::Ready(Ok(1))
    }

    fn poll_flush(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        self.flushed = true;
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// The writer takes no more axioms than its buffer holds while the
/// destination is slow, and a dropped future loses and repeats nothing.
#[tokio::test]
async fn a_slow_destination_holds_the_writer_back() {
    let ontology = OntologyId::named(Iri::known("http://e/o"));
    let mut writer = OwlJsonWriter::new(Slow::new(usize::MAX), DocumentForm::Lines);
    writer
        .write_header(&Header::new(ontology))
        .await
        .expect("header");
    let mut expected = Vec::new();
    let mut dropped = 0;
    for index in 0..4000 {
        let axiom = class(&format!("C{index}"));
        {
            let mut future = std::pin::pin!(writer.write_axiom(&axiom));
            let first = std::future::poll_fn(|context| Poll::Ready(future.as_mut().poll(context)));
            if let Poll::Ready(result) = first.await {
                result.expect("written");
                expected.push(axiom.clone().into());
                continue;
            }
        }
        dropped += 1;
        writer.write_axiom(&axiom).await.expect("written");
        expected.push(axiom.into());
    }
    assert!(dropped > 0, "the buffer is bounded");
    let sink = writer.finish().await.expect("finish");
    assert!(sink.flushed);
    let text = String::from_utf8(sink.taken).expect("UTF-8");
    assert_eq!(read(&text).await.expect("valid").entries, expected);
}

#[tokio::test]
async fn a_failed_destination_stops_the_writer() {
    let mut writer = OwlJsonWriter::new(Slow::new(10), DocumentForm::Lines);
    writer
        .write_header(&Header::default())
        .await
        .expect("header");
    let axiom = class(&"x".repeat(70_000));
    writer.write_axiom(&axiom).await.expect("buffered");
    let error = writer.write_axiom(&axiom).await.expect_err("no room");
    assert!(matches!(error, WriteError::Io(_)), "{error}");
    let error = writer.write_axiom(&axiom).await.expect_err("stopped");
    assert!(matches!(error, WriteError::Stopped), "{error}");
    assert!(matches!(writer.finish().await, Err(WriteError::Stopped)));
}
