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

A named entity is written as its IRI reference alone. Its kind follows from the
position, exactly as in Functional-Style Syntax. Where a position accepts
either a named entity or a complex expression, a string is the named entity
and an object is the expression:

```json
{"SubClassOf": [":Woman", ":Person"]}
{"ObjectPropertyDomain": [{"ObjectInverseOf": ":hasChild"}, ":Person"]}
```

Only a declaration names the entity kind. It is an axiom, and its key is the
kind:

```json
{"Class": ":Person"}
```

## Anonymous individuals

An anonymous individual is a string `"_:"` followed by a node label. The
label follows `BLANK_NODE_LABEL` of SPARQL 1.0, which is the `nodeID`
production of Functional-Style Syntax. A string that starts with `_:` is
never an IRI reference, because `_` is not a valid `PN_PREFIX`.

- **Scope.** As in the structural specification, §5.6.2, the scope of a node
  label is the ontology document. Within one document, equal labels denote the
  same anonymous individual, whatever lines they occur on. The same label in
  two documents denotes two different individuals. The header belongs to the
  document, and so do the axioms of every graph: a label in an ontology
  annotation, in the default graph and in a named graph denotes one individual.
- A writer that is given individuals of several scopes MUST NOT write them under
  one label. It fails, or gives them different labels.
- A reader that merges documents, for example to follow imports, MUST keep
  labels from different documents apart. It does this by pairing each label
  with a document scope, as the `owl-functional-codec` reader does with
  `with_blank_node_scope`.
- Writers MUST NOT rely on the spelling of labels: a round trip may rename
  labels consistently within a document. A canonical writer renames them as
  described in *Canonical form*.

An anonymous individual may appear wherever the structural specification
allows an `Individual`, an `AnnotationSubject` or an `AnnotationValue`.

## Literals

A literal is a construct with the key `Literal`. Its value is always an array of
one to three strings, because everything after the first is optional:

| Literal | OWL/JSON |
| --- | --- |
| plain string | `{"Literal": ["plain text"]}` |
| with a datatype | `{"Literal": ["51", "xsd:integer"]}` |
| with a language | `{"Literal": ["Vater", "@de"]}` |
| with a language and a base direction | `{"Literal": ["مؤلف", "@ar", "rtl"]}` |

1. The first item is the **lexical form**, any JSON string. It is preserved
   exactly as written: `"007"^^xsd:integer` and `"7"^^xsd:integer` are different
   literals, as they are structurally.
2. The optional second item is either a **datatype**, as an IRI reference, or a
   **language tag** with `@` in front. When it is absent, the datatype is
   `xsd:string`. A language tag is a string that matches the production
   `Language-Tag` of [RFC 5646, §2.1](https://www.rfc-editor.org/rfc/rfc5646#section-2.1),
   without regard to case, and that repeats no variant subtag (§2.2.5) and no
   extension singleton (§2.2.6). That can be decided without the registry of
   subtags: `@en-qq` is allowed although `qq` is no registered region.
3. The optional third item is the
   [RDF 1.2 base direction](https://www.w3.org/TR/rdf12-concepts/#dfn-base-direction),
   `"ltr"` or `"rtl"`. It is allowed only after a language tag.

**The `@` is unambiguous.** No IRI reference can start with it. By the grammar
in *IRI references*, a full IRI starts with `<`. A prefixed name starts with `:`
or with the first character of a `PN_PREFIX`, which is a `PN_CHARS_BASE`
character, and `@` is not one. A reader therefore decides from the first
character of the second item. The lexical form needs no escaping: an `@` in the
first item has no special meaning.

A literal's datatype follows from its items:

- With a language tag it is `rdf:langString`, or `rdf:dirLangString` (RDF 1.2)
  when there is also a direction. OWL 2 writes these literals as
  `rdf:PlainLiteral` values; the codec maps between the two as the structural
  specification, §5.7, describes.
- `rdf:PlainLiteral` as the second item is another way to write a plain string, or a
  string with a language. A reader MUST take it as that literal: `["tea@en", "rdf:PlainLiteral"]` is
  `["tea", "@en"]`, and `["tea@", "rdf:PlainLiteral"]` is `["tea"]`. The last `@`
  counts, so `["a@b@en", "rdf:PlainLiteral"]` is `["a@b", "@en"]`. A writer MUST NOT
  write this datatype for a literal.
- The lexical form of an `rdf:PlainLiteral` without an `@`, or with something other
  than a language tag after the last one, is
  [not valid](https://www.w3.org/TR/rdf-plain-literal/#Definition_of_the_rdf:PlainLiteral_Datatype).
  W3C gives it no meaning. A reader MUST take it as the plain string that it is:
  `["tea", "rdf:PlainLiteral"]` is `["tea"]`, and `jane.doe@example.com` stays whole.
  This repairs an error that is common: older versions of the OWL API wrote plain
  strings with this datatype and without the `@`. Kept as it was, such a string would
  not be equal to the same string written correctly, and could not be mapped to RDF.
- These rules are for literals only. `rdf:PlainLiteral` as a datatype, such as the
  range of a property, stays.
- `rdf:langString` and `rdf:dirLangString` MUST NOT be written as the second
  item (error `E12`). Such a literal needs a language tag, and with one the
  datatype is implied.
- An explicit `"xsd:string"` is allowed and means the same as no second item.
  The canonical form leaves it out, so equal literals have equal bytes.

OWL 2 (2012) Functional-Style Syntax and OWL/XML cannot express a base
direction. A writer converting a literal with a direction to either syntax MUST
fail with error `E22`. It MUST NOT drop the direction.

A literal is never written as a bare JSON string, so a string in an argument
position is always an IRI reference, an anonymous individual or a cardinality.

## Cardinalities

A cardinality (the first argument of the six cardinality restrictions) is a
JSON **string** of ASCII decimal digits with no leading zeros: `"0"`, `"1"`,
`"18446744073709551616"`. A JSON number in this position is error `E13`, not
the general `E09`, because the value is a cardinality in the wrong notation.
`null`, `true` and `false` are `E09` here as well. The structural specification
allows any non-negative integer, and many JSON implementations read numbers as
IEEE 754 doubles, which cannot represent large integers exactly. A string also
gives cardinalities a single canonical spelling.
