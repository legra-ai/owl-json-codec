//! Reading under every memory budget: same axioms, same promptness.

mod support;

use std::{
    pin::{Pin, pin},
    task::{Context, Poll, Waker},
};

use owl_json_codec::{MemoryBudget, OwlJsonReader, ReadOptions};
use support::{read_from, scope};
use tokio::io::{AsyncRead, ReadBuf};

/// Budgets from the minimum to far beyond every document below.
fn budgets() -> impl Iterator<Item = MemoryBudget> {
    let minimum = ReadOptions::MINIMUM_MEMORY_BUDGET.bytes();
    [minimum, minimum + 1, 1024, 4096, 1 << 20]
        .into_iter()
        .map(MemoryBudget::new)
        .chain([ReadOptions::DEFAULT_MEMORY_BUDGET])
}

fn options(budget: MemoryBudget) -> ReadOptions {
    ReadOptions::default().with_memory_budget(budget).unwrap()
}

/// Delivers the released bytes, then stays pending; counts its polls.
struct Stalling<'a> {
    released: &'a [u8],
    polls: usize,
}

impl AsyncRead for &mut Stalling<'_> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        self.polls += 1;
        if self.released.is_empty() {
            return Poll::Pending;
        }
        let (now, rest) = self
            .released
            .split_at(self.released.len().min(buffer.remaining()));
        buffer.put_slice(now);
        self.released = rest;
        Poll::Ready(Ok(()))
    }
}

const LINES: &str = "{\"owlJson\":\"1\",\"prefixes\":{\"\":\"urn:e:\"}}\n";
const PRETTY: &str = "{\"owlJson\":\"1\",\"prefixes\":{\"\":\"urn:e:\"},\"axioms\":[\n";
const AXIOM: &str = "{\"SubClassOf\":[\":A\",\":B\"]}";

/// An axiom longer than the smallest input buffers.
fn label() -> String {
    let text = "é".repeat(3000);
    format!("{{\"AnnotationAssertion\":[\"rdfs:label\",\":A\",{{\"Literal\":[\"{text}\"]}}]}}")
}

#[test]
fn an_axiom_is_returned_once_its_bytes_have_arrived() {
    let label = label();
    let released = [
        (0, LINES.to_owned()),
        (1, format!("{LINES}{AXIOM}\n{AXIOM}")),
        (3, format!("{LINES}{AXIOM}\n{label}\n{AXIOM}\n")),
        (0, PRETTY.to_owned()),
        (1, format!("{PRETTY}{AXIOM}")),
        (3, format!("{PRETTY}{AXIOM},\n{label},{AXIOM}")),
    ];
    for budget in budgets() {
        for (expected, document) in &released {
            let mut source = Stalling {
                released: document.as_bytes(),
                polls: 0,
            };
            let mut reader = OwlJsonReader::new(&mut source, scope(), options(budget));
            let mut cx = Context::from_waker(Waker::noop());
            assert!(pin!(reader.header()).poll(&mut cx).is_ready());
            for number in 1..=*expected {
                let pull = pin!(reader.next_axiom()).poll(&mut cx);
                assert!(
                    matches!(pull, Poll::Ready(Ok(Some(_)))),
                    "{budget:?} withheld axiom {number} of {expected}: {pull:?}"
                );
            }
            assert!(pin!(reader.next_axiom()).poll(&mut cx).is_pending());
        }
    }
}

#[test]
fn the_source_is_read_only_while_polled() {
    let document = format!("{LINES}{AXIOM}\n{AXIOM}\n");
    for budget in budgets() {
        let mut source = Stalling {
            released: document.as_bytes(),
            polls: 0,
        };
        let mut reader = OwlJsonReader::new(&mut source, scope(), options(budget));
        drop(reader.next_axiom());
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..2 {
            assert!(pin!(reader.next_axiom()).poll(&mut cx).is_ready());
        }
        drop(reader);
        // The document fits in one read of any budget.
        assert_eq!(source.polls, 1, "{budget:?}");
    }
}

#[tokio::test]
async fn every_budget_reads_the_same_axioms() {
    let label = label();
    let axioms: Vec<String> = (0..4000)
        .map(|index: usize| match index % 900 {
            0 => label.clone(),
            _ => format!("{{\"SubClassOf\":[\":A{index}\",\":B\"]}}"),
        })
        .collect();
    let lines = format!("{LINES}{}\n", axioms.join("\n"));
    let pretty = format!("{PRETTY}{}\n]}}\n", axioms.join(",\n"));
    for document in [lines, pretty] {
        let expected = read_from(document.as_bytes(), ReadOptions::default())
            .await
            .unwrap();
        assert_eq!(expected.entries.len(), 4000);
        for budget in budgets() {
            let found = read_from(document.as_bytes(), options(budget)).await;
            assert!(found.unwrap() == expected, "{budget:?}");
        }
    }
}

#[test]
fn a_budget_below_the_minimum_is_a_typed_error() {
    let minimum = ReadOptions::MINIMUM_MEMORY_BUDGET;
    let budget = MemoryBudget::new(minimum.bytes() - 1);
    let error = ReadOptions::default()
        .with_memory_budget(budget)
        .unwrap_err();
    assert_eq!((error.requested(), error.minimum()), (budget, minimum));
}
