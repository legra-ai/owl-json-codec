# owl-json-codec

[![CI](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/ci.yml)
[![GraphArch](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml/badge.svg)](https://github.com/legra-ai/owl-json-codec/actions/workflows/grapharch.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/legra-ai/owl-json-codec/blob/main/LICENSE)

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
| File extension | `.owj` |
| Format version | `1` (Editor's Draft) |

## Contents

- [`spec/`](https://github.com/legra-ai/owl-json-codec/tree/main/spec): the specification as Markdown sources, with the GraphArch
  publication definitions in [`publication/`](https://github.com/legra-ai/owl-json-codec/tree/main/publication).
  The GraphArch workflow renders it as a standards-style specification and
  publishes it to the
  [project site](https://legra-ai.github.io/owl-json-codec/).
- [`schema/`](https://github.com/legra-ai/owl-json-codec/tree/main/schema): JSON Schema 2020-12 for the header line, the axiom line
  and the single-document pretty form.
- [`examples/`](https://github.com/legra-ai/owl-json-codec/tree/main/examples): the complete OWL 2 Primer ontology in both forms,
  tricky cases, the named-graph extension, and invalid documents with their
  expected error codes. The Primer imports an IRI that ends in `.owl`. That IRI
  is the W3C's own. The media type decides the syntax of the imported document;
  the suffix is only a last resort.
- [`scripts/test_spec_artifacts.py`](https://github.com/legra-ai/owl-json-codec/tree/main/scripts/test_spec_artifacts.py): validates
  the examples against the schemas. CI runs it.

## Related projects

- [owl-structural-model](https://github.com/legra-ai/owl-structural-model)
- [owl-functional-codec](https://github.com/legra-ai/owl-functional-codec)
- [owl-xml-codec](https://github.com/legra-ai/owl-xml-codec)
- [owl-manchester-codec](https://github.com/legra-ai/owl-manchester-codec)
- [owl-rdf-mapping](https://github.com/legra-ai/owl-rdf-mapping)
- [owl-profile-validator](https://github.com/legra-ai/owl-profile-validator)
- [iri-namespace](https://github.com/legra-ai/iri-namespace)

See the [OWL ecosystem map](https://github.com/legra-ai/owl-structural-model/blob/main/ECOSYSTEM.md).

## License

Apache-2.0. The Primer example is derived from the
[OWL 2 Primer (Second Edition)](https://www.w3.org/TR/2012/REC-owl2-primer-20121211/),
© 2012 W3C (MIT, ERCIM, Keio), under the
[W3C document license](https://www.w3.org/copyright/document-license-2023/).
