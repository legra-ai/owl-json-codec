//! Time and peak heap of reading and writing one ontology as OWL/JSON and in
//! functional syntax. There is no other OWL/JSON implementation to compare
//! with, so `owl-functional-codec` sets the scale: it produces the same values
//! from a smaller text.
//!
//! Run with `cargo bench --bench comparison`. `BENCH_CLASSES` sets the size
//! of the generated ontology; without `--bench`, as under `cargo test`, a
//! small corpus runs as a smoke test. `BENCH_SUBJECT=<index>` runs only that
//! subject repeatedly, for a profiler.

mod codec;
mod corpus;
mod measure;
mod subjects;

use codec::Codec;
use corpus::Corpus;
use measure::{Measurement, PeakAllocator};
use owl_functional_codec::Event;
use subjects::Subject;

#[global_allocator]
static ALLOCATOR: PeakAllocator = PeakAllocator::new();

fn main() {
    let codec = Codec::new();
    let corpus = Corpus::from_env(&codec);
    println!(
        "corpus: {} classes, {} axioms",
        corpus.classes(),
        corpus.axioms()
    );
    if let Some(subject) = Subject::from_env() {
        let input = subject.prepare(&codec, &corpus);
        for _ in 0..10 {
            subject.execute(&codec, &input, &corpus);
        }
        return;
    }
    assert_equivalent(&codec, &corpus);
    println!("{}", Measurement::HEADER);
    for subject in Subject::ALL {
        println!(
            "{}",
            Measurement::take(&ALLOCATOR, subject, &codec, &corpus)
        );
    }
}

/// Every syntax must give the same axioms, or the comparison means nothing.
fn assert_equivalent(codec: &Codec, corpus: &Corpus) {
    let events = codec.events(corpus.functional());
    for text in [corpus.lines(), corpus.pretty()] {
        let document = codec.document(text);
        let mut entries = document.entries.iter();
        for event in &events {
            if let Event::Axiom(axiom) = event {
                assert_eq!(entries.next().map(|entry| entry.axiom()), Some(&**axiom));
            }
        }
        assert!(entries.next().is_none());
    }
}
