# JSON Schema

Three [JSON Schema 2020-12](https://json-schema.org/draft/2020-12) documents
describe the format. Each is self-contained, with all shared definitions under
`$defs`:

| Schema | Validates | Download |
| --- | --- | --- |
| Header line | line 1 of a line document | [owl-json-header.schema.json](https://github.com/legra-ai/owl-json-codec/blob/main/schema/owl-json-header.schema.json) |
| Axiom line | any later line of a line document | [owl-json-axiom.schema.json](https://github.com/legra-ai/owl-json-codec/blob/main/schema/owl-json-axiom.schema.json) |
| Pretty document | a whole pretty document | [owl-json-document.schema.json](https://github.com/legra-ai/owl-json-codec/blob/main/schema/owl-json-document.schema.json) |

The schemas catch most errors. Some rules are beyond what a schema can
check, and only a reader enforces them:

- prefix expansion and the absoluteness of IRIs (`E10`, `E11`): the
  schema checks only the lexical shape;
- the full `PN_LOCAL` and `BLANK_NODE_LABEL` productions, which the schema
  approximates;
- document-level rules: header first (`E01`), and `graph` without the
  header extension (`E20`). The pretty-form schema checks `E20` itself;
- duplicate member names (`E04`), which JSON Schema validators cannot see
  after parsing;
- resource limits (`E24`).

## Relation to owl-structural-model

[`owl-structural-model`](https://crates.io/crates/owl-structural-model)
is the Rust typed model of the structural specification that the codec reads
into and writes from. Its catalogs `AxiomKind`, `ClassExpressionKind` and
`DataRangeKind` name every construct. The construct tables in this
specification, and the schemas generated from them, were checked against
those catalogs in `owl-structural-model` 2.3.32:

| Catalog | Kinds | In OWL/JSON |
| --- | --- | --- |
| `AxiomKind` | 37 | 37 axiom `type` values, one to one |
| `ClassExpressionKind` | 18 | 17 object `type` values; the 18th, `Class`, is a named class written as an IRI reference |
| `DataRangeKind` | 6 | 5 object `type` values; the 6th, `Datatype`, is written as an IRI reference |

The codec implementation will make this a test. It will iterate the model's
catalogs and assert that the schemas define exactly those constructs, so
that a change on either side fails the build. The model's own Serde
derivation uses Rust field names, such as `sub_class`, and externally tagged
enums. It is not OWL/JSON. The codec maps between the two explicitly.

## Examples and checks

The repository's `scripts/test_spec_artifacts.py` validates every example
against these schemas. It checks that every file in `examples/invalid/` is
rejected, and that the pretty Primer document is equivalent to its line form
under the rule in [Pretty form](#pretty-form). CI runs the script.
