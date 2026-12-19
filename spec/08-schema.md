Three [JSON Schema 2020-12](https://json-schema.org/draft/2020-12) documents
describe the format. Each is self-contained, with all shared definitions under
`$defs`:

| Schema | Validates | Published as |
| --- | --- | --- |
| Header line | line 1 of a line document | [owl-json-header.schema.json](https://legra-ai.github.io/owl-json-codec/data/schemas/schema/owl-json-header.schema.json/) |
| Axiom line | any later line of a line document | [owl-json-axiom.schema.json](https://legra-ai.github.io/owl-json-codec/data/schemas/schema/owl-json-axiom.schema.json/) |
| Pretty document | a whole pretty document | [owl-json-document.schema.json](https://legra-ai.github.io/owl-json-codec/data/schemas/schema/owl-json-document.schema.json/) |

Argument arrays are described by position with `prefixItems`. The schemas catch
most errors. Some rules are beyond what a schema can
check, and only a reader enforces them:

- prefix expansion and the absoluteness of IRIs (`E10`, `E11`): the
  schema checks only the lexical shape;
- the full `PN_LOCAL` and `BLANK_NODE_LABEL` productions, which the schema
  approximates;
- document-level rules: header first (`E01`), and `graph` without the
  header extension (`E20`). The pretty-form schema checks `E20` itself;
- member order: the construct key comes first (`E07`). JSON Schema ignores
  member order;
- the order inside two variable-length arrays: that only the last element of a
  data quantifier is a data range (`E06`), and that facets and values
  alternate after the first pair (`E08`);
- the arity of data ranges (`E25`);
- duplicate member names (`E04`), which JSON Schema validators cannot see
  after parsing;
- resource limits (`E24`);
- import resolution (the `I` codes), which is not part of reading a document.

## Relation to owl-structural-model

[`owl-structural-model`](https://crates.io/crates/owl-structural-model)
is the Rust typed model of the structural specification that the codec reads
into and writes from. Its catalogs `AxiomKind`, `ClassExpressionKind` and
`DataRangeKind` name every construct. The construct tables in this
specification, and the schemas generated with them, were checked against
those catalogs in `owl-structural-model` 2.3.34:

| Catalog | Kinds | In OWL/JSON |
| --- | --- | --- |
| `AxiomKind` | 37 | 36 construct keys, one to one; the 37th, `Declaration`, is written as one of the six entity kinds |
| `ClassExpressionKind` | 18 | 17 construct keys; the 18th, `Class`, is a named class written as an IRI reference |
| `DataRangeKind` | 6 | 5 construct keys; the 6th, `Datatype`, is written as an IRI reference |

Two types of that model concern the arity of data ranges, which OWL/JSON takes
from the position (see *Arity of data ranges*):

- `UnaryDataRange` is the range of the data cardinalities and of
  `DataPropertyRange`. The reader builds it directly in those positions.
- `DataRange::NaryDatatype` is a named datatype with an arity of two or more. The
  reader builds it for a named datatype in a data quantifier with two or more
  properties, with the number of properties as its arity. The writer emits the
  IRI alone.

The codec implementation will make this a test. It will iterate the model's
catalogs and assert that the schemas define exactly those constructs, so
that a change on either side fails the build. The model's own Serde
derivation uses Rust field names, such as `sub_class`, and externally tagged
enums. It is not OWL/JSON. The codec maps between the two explicitly.

## Examples and checks

The repository's `scripts/test_spec_artifacts.py` validates every example
against these schemas. It checks that every file in `examples/invalid/` is
rejected, that JCS order puts the construct key first, and that the pretty Primer document is equivalent to its line form
under the rule in *Pretty form*. CI runs the script (see
[Building and checking](https://legra-ai.github.io/owl-json-codec/docs/development/)).
