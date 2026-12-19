# owl-json-codec

[![CI](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml)
[![GraphArch](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://legra-ai.github.io/owl-json-codec/licenses/LICENSE/)

OWL/JSON is a JSON serialization of the
[OWL 2 Structural Specification](https://www.w3.org/TR/owl2-syntax/). Each
structural construct becomes one JSON object, with the construct
name as its key and the arguments in Functional-Style Syntax order, as in
`{"SubClassOf": [":Father", ":Man"]}`. The canonical form is JSON
Lines: a header line, then one axiom per line.

This repository currently holds the **specification only**. The codec
implementation, a Rust crate reading and writing OWL/JSON with
[`owl-structural-model`](https://crates.io/crates/owl-structural-model)
values, follows after the specification has been reviewed. Until then the
crate is `publish = false`.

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
| Rust crate | [Code](https://legra-ai.github.io/owl-json-codec/code/) |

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
