# owl-json-codec

[![CI](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/owl-json-codec.svg)](https://crates.io/crates/owl-json-codec)
[![GraphArch](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://legra-ai.github.io/owl-json-codec/licenses/LICENSE/)

OWL/JSON is a JSON serialization of the
[OWL 2 Structural Specification](https://www.w3.org/TR/owl2-syntax/). Each
structural construct becomes one JSON object, with the construct
name as its key and the arguments in Functional-Style Syntax order, as in
`{"SubClassOf": [":Father", ":Man"]}`. The line form is JSON
Lines: a header line, then one axiom per line.

This repository holds the specification and its implementation, a Rust crate
that reads and writes OWL/JSON as
[`owl-structural-model`](https://crates.io/crates/owl-structural-model)
values:

- `OwlJsonReader` pulls the header and then one axiom at a time from any Tokio
  `AsyncRead`, in either form. Memory follows the largest axiom, not the
  document. Every rejected document gives the specification's error code, the
  line and byte, and a JSON path. `event_position` tells the line and byte at
  which the last axiom starts, for a message about one that could be read.
- `OwlJsonWriter` writes either form, one axiom at a time, and waits when the
  destination is slow.
  The pretty form can be laid out as you like: `with_line_width`,
  `write_empty_line` between two axioms, `with_full_addresses` for the ontology
  and its imports, and `with_codes_for` for characters that nobody sees.
- `CanonicalWriter` writes the canonical form, whose bytes are the same for
  every order, form and choice of prefixes. It sorts on disk through
  [`sort-governor`](https://crates.io/crates/sort-governor) when the axioms do
  not fit in memory. Anonymous individuals get labels that follow from what the
  document says about them. `CanonicalLimits` bounds the time and memory for
  individuals that are hard to tell apart; beyond it the writer gives error
  `E23` and never another result. Tied individuals that axioms connect must fit
  in `CanonicalLimits::cluster_bytes`, 256 MiB by default; that is about
  200,000 contacts each for two people who know each other.

```rust
use iri_rfc3987::Iri;
use owl_json_codec::{DocumentForm, OwlJsonReader, OwlJsonWriter, ReadOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = tokio::fs::File::open("family.owjl").await?;
    let target = tokio::fs::File::create("family.owj").await?;
    // Names the document, to keep its anonymous individuals apart from others.
    let scope = Iri::parse("urn:example:family")?.into();

    let mut reader = OwlJsonReader::new(source, scope, ReadOptions::default());
    let mut writer = OwlJsonWriter::new(target, DocumentForm::Pretty);
    writer.write_header(reader.header().await?).await?;
    while let Some(entry) = reader.next_axiom().await? {
        writer.write_entry(&entry).await?;
    }
    writer.finish().await?;
    Ok(())
}
```

Imports and their locations are read, exposed and written back. The crate does
not load the imported documents.

| Item | Value |
| --- | --- |
| Media types | `application/owl+json` (pretty form), `application/owl+jsonl` (line form) |
| File extensions | `.owj` (pretty form), `.owjl` (line form) |
| Format version | `1` (Editor's Draft) |

## Memory

The reader takes bytes from the source into one input buffer.
`ReadOptions::with_memory_budget` sets how many bytes that buffer may take to
read ahead. The budget changes speed and memory, never which axioms are read
or when one is returned: an axiom is returned as soon as its bytes have
arrived, whatever the size of the buffer.

```rust
use owl_json_codec::{MemoryBudget, MemoryBudgetError, ReadOptions};

fn frugal() -> Result<ReadOptions, MemoryBudgetError> {
    ReadOptions::default().with_memory_budget(MemoryBudget::new(4 * 1024))
}
```

`MemoryBudget` and `MemoryBudgetError` come from
[`memory-budget`](https://docs.rs/memory-budget/latest/memory_budget/reader/),
which the other codecs share. The default is 64 KiB. The smallest budget is
512 bytes, and less is refused with `MemoryBudgetError`. The buffer starts at
8 KiB, or at a smaller budget, and doubles only while reads fill it, so a
small document or a slow source never pays for a large budget.

Time relative to the default, and peak heap, for a generated document of
8.1 MB (median of six hosted runners: AMD EPYC 9V74, Intel Xeon 6975P-C and
Neoverse-N2):

| Budget | Time, in memory | Time, `tokio::fs` | Peak heap, in memory | Peak heap, `tokio::fs` |
| ---: | ---: | ---: | ---: | ---: |
| 512 B | 1.00 | 4.2 | 2.9 KB | 3.5 KB |
| 1 KiB | 1.01 | 2.4 | 3.5 KB | 4.5 KB |
| 4 KiB | 1.01 | 1.35 | 6.5 KB | 10.6 KB |
| 8 KiB | 1.01 | 1.17 | 10.6 KB | 18.8 KB |
| 16 KiB | 1.01 | 1.09 | 18.8 KB | 35.2 KB |
| 32 KiB | 1.00 | 1.04 | 35.2 KB | 68.0 KB |
| 64 KiB (default) | 1.00 | 1.00 | 68.0 KB | 134 KB |
| 256 KiB | 1.00 | 0.99 | 265 KB | 527 KB |

Every read of a `tokio::fs::File` is a round trip to another thread, so there
a larger buffer pays, and the file holds a buffer of the same size. A document
of 0.5 to 4 KB takes 10.6 KB of heap in memory and 18.8 KB through
`tokio::fs`.

The budget is not a cap on the reader's heap. These parts depend on the
document and come on top of it:

| Memory | Limit |
| --- | --- |
| A line, or in the pretty form the header or an axiom, that is longer than the input buffer, which grows to hold it and keeps that size | `Limits::line_bytes`, 16 MiB by default; the buffer can be about twice as large |
| The header with its prefixes | `Limits::line_bytes` and `Limits::prefixes` |
| The axiom being read, or the error that rejects it | `Limits::line_bytes`, `Limits::operands`, `Limits::nesting_depth` and `Limits::expanded_bytes`, because a short prefixed name can stand for a long IRI |
| The names of the distinct graphs a flattening reader counts | `Limits::graphs` and `Limits::graph_bytes` |

The defaults suit documents from unknown senders. Input that crosses a limit,
like any invalid input, gives a typed error with its position and JSON path,
and the reader stops there.

## As a format for any program

A loader or a validator that takes any `OntologyFormat` of `owl-structural-model`
needs no codec of its own. With the feature `format`, `OwlJsonFormat` is that
format for OWL/JSON, in both forms:

```toml
owl-json-codec = { version = "0.0", features = ["format"] }
```

It gives the header first and then the annotations and axioms as a stream with
back-pressure. An error has its code, its JSON path and its place; a document that
is too large for the limits is an error of the kind `Limit`.

## Documentation

| Topic | Where |
| --- | --- |
| The format | [OWL/JSON specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/), an Editor's Draft |
| JSON Schema 2020-12 | [Schemas](https://legra-ai.github.io/owl-json-codec/data/schemas/) for the header line, the axiom line and the pretty form |
| Valid documents | [Examples](https://legra-ai.github.io/owl-json-codec/docs/examples/): the OWL 2 Primer ontology in both forms, tricky cases, import locations and the named-graph extension |
| Documents a reader rejects | [Invalid examples](https://legra-ai.github.io/owl-json-codec/docs/invalid-examples/), each with its expected error code |
| Sources, site build and checks | [Building and checking](https://legra-ai.github.io/owl-json-codec/docs/development/) |
| Rust crate | [API](https://docs.rs/owl-json-codec) and [code](https://legra-ai.github.io/owl-json-codec/code/) |

## Related projects

- [owl-structural-model](https://github.com/legra-ai/owl-structural-model)
- [owl-functional-codec](https://github.com/legra-ai/owl-functional-codec)
- [owl-xml-codec](https://github.com/legra-ai/owl-xml-codec)
- [owl-manchester-codec](https://github.com/legra-ai/owl-manchester-codec)
- [owl-rdf-mapping](https://github.com/legra-ai/owl-rdf-mapping)
- [owl-profile-validator](https://github.com/legra-ai/owl-profile-validator)
- [iri-namespace](https://github.com/legra-ai/iri-namespace)

See the [OWL ecosystem map](https://legra-ai.github.io/owl-structural-model/ECOSYSTEM/).

## License

Apache-2.0. The Primer example is derived from the
[OWL 2 Primer (Second Edition)](https://www.w3.org/TR/2012/REC-owl2-primer-20121211/),
© 2012 W3C (MIT, ERCIM, Keio), under the
[W3C document license](https://www.w3.org/copyright/document-license-2023/).
