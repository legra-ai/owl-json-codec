# IRIs, literals and individuals

## IRI references

Wherever the structural specification has an IRI, OWL/JSON has a JSON string
that holds an **IRI reference** in one of two forms:

```text
iriReference  ::= fullIri | prefixedName
fullIri       ::= '<' IRI '>'
prefixedName  ::= PNAME_LN
```

- `IRI` is an absolute IRI as defined by
  [RFC 3987](https://www.rfc-editor.org/rfc/rfc3987) (production `IRI`).
  Relative references are not allowed, and there is no base IRI. This matches
  Functional-Style Syntax, which also has no base IRI.
- `PNAME_LN` is the production of the
  [SPARQL 1.0 grammar](https://www.w3.org/TR/2008/REC-rdf-sparql-query-20080115/#rPNAME_LN),
  the same production that Functional-Style Syntax uses for `abbreviatedIRI`:
  `PNAME_NS PN_LOCAL`, where `PNAME_NS ::= PN_PREFIX? ':'`. The local part is
  not empty, and it has no escapes: SPARQL 1.0 `PN_LOCAL` has none.
- A prefixed name expands to the prefix's IRI followed by the local part. The
  result MUST be an absolute IRI (error `E10`). A prefixed name whose prefix
  is not declared is an error (`E11`).
- The angle brackets make the two forms unambiguous. A string such as
  `"http:x"` is a prefixed name with prefix `http`. It is never read as an
  IRI.

The four standard prefixes of the structural specification, §2.4, are
predeclared:

| Prefix | IRI |
| --- | --- |
| `rdf` | `http://www.w3.org/1999/02/22-rdf-syntax-ns#` |
| `rdfs` | `http://www.w3.org/2000/01/rdf-schema#` |
| `xsd` | `http://www.w3.org/2001/XMLSchema#` |
| `owl` | `http://www.w3.org/2002/07/owl#` |

A `prefixes` object MAY repeat one of these with its standard IRI. Binding a
standard prefix to any other IRI is an error (`E11`). Writers SHOULD omit the
standard prefixes. Prefix labels match `PN_PREFIX` of SPARQL 1.0, or are
empty. The label is written without its colon: `{"": "http://example.com/"}`
declares the empty prefix used in `":Person"`. Prefix values are absolute
IRIs written without angle brackets.

### Writing IRIs

A writer MAY write any IRI in full. A writer that abbreviates SHOULD use the
declared prefix with the longest IRI whose remaining local part is a SPARQL
1.0 `PN_LOCAL`. It writes the IRI in full when there is no such prefix. This is
the rule the Functional-Style writer of the codec family uses.

### iri-namespace syntax variant

Prefix declaration, expansion and abbreviation are implemented by
[`iri-namespace`](https://crates.io/crates/iri-namespace) through its
`NameSyntax` enumeration. That enumeration has one variant per concrete
syntax. OWL/JSON needs a new variant, `NameSyntax::OwlJson`, with these
properties:

| Property | Value for `OwlJson` | Same as |
| --- | --- | --- |
| `local_grammar()` | `LocalGrammar::PnLocalSparql10` | `OwlFunctional` |
| `accepts_prefix()` | `PN_PREFIX` or empty | `OwlFunctional` |
| `allows_relative_iris()` | `false` | `OwlFunctional` |
| `candidate_selection()` | `LongestNamespace` | `OwlFunctional` |
| `write_iri()` | `<iri>` (the caller then applies JSON string escaping) | `OwlFunctional` |

The variant gets its own name, rather than reusing `OwlFunctional`, so that
diagnostics name the syntax the user actually wrote, and so that the two
syntaxes can diverge later without changes at the call sites. The variant is
to be added in a small `iri-namespace` pull request when the codec
implementation starts.

## Entities

In a position where the structural specification requires a named entity of
a known kind, the entity is written as its IRI reference alone. These are the
`class` of `DisjointUnion`, every `DataProperty`, every `AnnotationProperty`,
every `Datatype`, the object property inside `ObjectInverseOf`, and a named
`Individual`. The kind follows from the position, exactly as in
Functional-Style Syntax.

Where a position accepts either a named entity or a complex expression
(`ClassExpression`, `ObjectPropertyExpression`, `DataRange`), a string is the
named entity and an object is the expression:

```json
{"type":"SubClassOf","subClassExpression":":Woman","superClassExpression":":Person"}
{"type":"ObjectPropertyDomain","objectPropertyExpression":{"type":"ObjectInverseOf","objectProperty":":hasChild"},"domain":":Person"}
```

A string in these positions is the abbreviated form of the structural
entity, not a different construct. It is the only exception to "one object
per construct", and it does not lose any information.

Only `Declaration` names the entity kind explicitly:

```json
{"type":"Declaration","entity":{"type":"Class","entityIRI":":Person"}}
```

The `type` of an entity object is one of `Class`, `Datatype`,
`ObjectProperty`, `DataProperty`, `AnnotationProperty` or
`NamedIndividual`, and its only other member is `entityIRI`.

## Anonymous individuals

An anonymous individual is a string `"_:"` followed by a node label. The
label follows `BLANK_NODE_LABEL` of SPARQL 1.0, which is the `nodeID`
production of Functional-Style Syntax. A string that starts with `_:` is
never an IRI reference, because `_` is not a valid `PN_PREFIX`.

- **Scope.** As in the structural specification, §5.6.2, the scope of a node
  label is the ontology document. Within one document, equal labels denote the
  same anonymous individual, whatever lines they occur on. The same label in
  two documents denotes two different individuals.
- A reader that merges documents, for example to follow imports, MUST keep
  labels from different documents apart. It does this by pairing each label
  with a document scope, as the `owl-functional-codec` reader does with
  `with_blank_node_scope`.
- Writers MUST NOT rely on the spelling of labels: a round trip may rename
  labels consistently within a document. A canonical writer renames them as
  described in [Canonical form](#canonical-form).

An anonymous individual may appear wherever the structural specification
allows an `Individual`, an `AnnotationSubject` or an `AnnotationValue`.

## Literals

A literal is always an object:

| Member | Value | Required |
| --- | --- | --- |
| `type` | `"Literal"` | yes |
| `lexicalForm` | any JSON string | yes |
| `datatype` | IRI reference | no |
| `langTag` | language tag ([BCP 47](https://www.rfc-editor.org/info/bcp47) syntax) | no |
| `direction` | `"ltr"` or `"rtl"` | no; requires `langTag` |

- With neither `datatype` nor `langTag`, the literal is `"…"^^xsd:string`,
  the same abbreviation as in Functional-Style Syntax.
- `langTag` and `datatype` are mutually exclusive (error `E12`). With
  `langTag`, the datatype is `rdf:langString` (RDF 1.1 / 1.2), or
  `rdf:dirLangString` (RDF 1.2) when `direction` is present. OWL 2 writes
  these literals as `rdf:PlainLiteral` values; the codec maps between the
  two as the structural specification, §5.7, describes.
- `direction` is the [RDF 1.2 base direction](https://www.w3.org/TR/rdf12-concepts/#dfn-base-direction).
  OWL 2 (2012) Functional-Style Syntax and OWL/XML cannot express it. A
  writer converting a literal with a direction to either syntax MUST fail
  with error `E22`. It MUST NOT drop the direction.
- `lexicalForm` is preserved exactly as written. `"007"^^xsd:integer` and
  `"7"^^xsd:integer` are different literals, as they are structurally.
- A literal is never written as a bare JSON string, number or boolean, so a
  string value is always an IRI reference or an anonymous individual.

## Cardinalities

A cardinality (the `cardinality` member of the six cardinality
restrictions) is a JSON **string** of ASCII decimal digits with no leading
zeros: `"0"`, `"1"`, `"18446744073709551616"`. JSON numbers are not allowed
(error `E13`). The structural specification allows any non-negative integer,
and many JSON implementations read numbers as IEEE 754 doubles, which cannot
represent large integers exactly. A string also gives cardinalities a single
canonical spelling.
