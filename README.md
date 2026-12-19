# owl-json-codec

[![CI](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/owl-json-codec.svg)](https://crates.io/crates/owl-json-codec)
[![GraphArch](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://legra-ai.github.io/owl-json-codec/licenses/LICENSE/)

OWL/JSON is a JSON serialization of the
[OWL 2 Structural Specification](https://www.w3.org/TR/owl2-syntax/). Each
structural construct becomes one JSON object, with the construct
name as its key and the arguments in Functional-Style Syntax order, as in
`{"SubClassOf": [":Father", ":Man"]}`. The canonical form is JSON
Lines: a header line, then one axiom per line.

This repository holds the specification and its implementation, a Rust crate
that reads and writes OWL/JSON as
[`owl-structural-model`](https://crates.io/crates/owl-structural-model)
values:

- `OwlJsonReader` pulls the header and then one axiom at a time from any Tokio
  `AsyncRead`, in either form. Memory follows the largest axiom, not the
  document. Every rejected document gives the specification's error code, a
  position and a JSON path.
- `OwlJsonWriter` writes either form, one axiom at a time, and waits when the
  destination is slow.
- `CanonicalWriter` writes the canonical form, whose bytes are the same for
  every order, form and choice of prefixes. It sorts on disk through
  [`sort-governor`](https://crates.io/crates/sort-governor) when the axioms do
  not fit in memory.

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
| Media types | `application/owl+json` (pretty form), `application/owl+jsonl` (canonical line form) |
| File extensions | `.owj` (pretty form), `.owjl` (canonical line form) |
| Format version | `1` (Editor's Draft) |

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
