## The OWL 2 Primer ontology

The complete Functional-Syntax sample ontology of the
[OWL 2 Primer (Second Edition), section 13](https://www.w3.org/TR/2012/REC-owl2-primer-20121211/#Appendix:_The_Complete_Sample_Ontology)
translates into 112 lines: one header line and 111 axiom lines. The two
redundant declarations of the standard prefixes `xsd:` and `owl:` are
left out, as writers SHOULD do. The Primer itself uses the undeclared
standard prefix `rdfs:`, which works because the standard prefixes are
predeclared. The full files are:

- line form: [examples/primer.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/primer.owj)
- pretty form: [examples/primer.pretty.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/primer.pretty.owj)

The Primer is © 2012 W3C (MIT, ERCIM, Keio), used under the
[W3C document license](https://www.w3.org/copyright/document-license-2023/).
**The import IRI is the Primer's own.** `<http://example.org/otherOntologies/families.owl>`
is copied unchanged from the W3C example. Its `.owl` ending does not state that
the imported document is RDF/XML: the media type of the response decides, and the
suffix is only a last resort when there is no useful one. Nor does it mean that
OWL/JSON ontologies import `.owl` files (see *Resolving imports*).

Selected lines, each a complete line of the line form:

```json
{"owlJson":"1","prefixes":{"":"http://example.com/owl/families/","otherOnt":"http://example.org/otherOntologies/families/"},"ontology":"<http://example.com/owl/families>","imports":["<http://example.org/otherOntologies/families.owl>"]}
{"NamedIndividual":":John"}
{"AnnotationAssertion":["rdfs:comment",":Person",{"Literal":["Represents the set of all people."]}]}
{"Datatype":":toddlerAge"}
{"SubObjectPropertyOf":[{"ObjectPropertyChain":[":hasParent",":hasParent"]},":hasGrandparent"]}
{"InverseObjectProperties":[":hasParent",":hasChild"]}
{"EquivalentDataProperties":[":hasAge","otherOnt:age"]}
{"SubClassOf":[":Woman",":Person"]}
{"SubClassOf":[":Teenager",{"DataSomeValuesFrom":[":hasAge",{"DatatypeRestriction":["xsd:integer","xsd:minExclusive",{"Literal":["12","xsd:integer"]},"xsd:maxInclusive",{"Literal":["19","xsd:integer"]}]}]}]}
{"SubClassOf":[":Man",":Person"],"annotations":[{"Annotation":["rdfs:comment",{"Literal":["States that every man is a person."]}]}]}
{"SubClassOf":[{"ObjectIntersectionOf":[{"ObjectOneOf":[":Mary",":Bill",":Meg"]},":Female"]},{"ObjectIntersectionOf":[":Parent",{"ObjectMaxCardinality":["1",":hasChild"]},{"ObjectAllValuesFrom":[":hasChild",":Female"]}]}]}
{"HasKey":[":Person",[],[":hasSSN"]]}
{"DatatypeDefinition":[":personAge",{"DatatypeRestriction":["xsd:integer","xsd:minInclusive",{"Literal":["0","xsd:integer"]},"xsd:maxInclusive",{"Literal":["150","xsd:integer"]}]}]}
{"ClassAssertion":[{"ObjectExactCardinality":["5",":hasChild"]},":John"]}
{"NegativeObjectPropertyAssertion":[":hasDaughter",":Bill",":Susan"]}
{"SameIndividual":[":John","otherOnt:JohnBrown"]}
```

Each of these lines corresponds to a Functional-Syntax axiom of the Primer,
in the same order. For example,
`SubClassOf( Annotation( rdfs:comment "States that every man is a person." ) :Man :Person )`
becomes the `SubClassOf` line with an `annotations` member,
`ClassAssertion( ObjectExactCardinality( 5 :hasChild ) :John )` becomes the
line with `{"ObjectExactCardinality": ["5", ":hasChild"]}`, without a filler, and
`HasKey( :Person () ( :hasSSN ) )` keeps its empty object-property group as
an empty array.

The pretty form of the same document starts like this, with the same import IRI
from the Primer:

```json
{
  "owlJson": "1",
  "prefixes": {
    "": "http://example.com/owl/families/",
    "otherOnt": "http://example.org/otherOntologies/families/"
  },
  "ontology": "<http://example.com/owl/families>",
  "imports": ["<http://example.org/otherOntologies/families.owl>"],
  "axioms": [
    {"NamedIndividual": ":John"},
    {"NamedIndividual": ":Mary"},
    {"NamedIndividual": ":Jim"},
    {"NamedIndividual": ":James"},
    {"NamedIndividual": ":Jack"},
    {"NamedIndividual": ":Bill"},
    {"NamedIndividual": ":Susan"},
    {"Class": ":Person"},
    …
  ]
}
```

## Tricky cases

The file [examples/tricky-annotations-anonymous.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/tricky-annotations-anonymous.owj)
covers a version IRI, two imports, ontology annotations, an anonymous
individual used both as an annotation value and as an assertion subject,
annotations nested three deep, an RDF 1.2 right-to-left literal, an inverse
property inside a property chain, an unqualified cardinality, a cardinality
beyond 2^64, data quantifiers over two properties with binary data ranges,
a `DisjointUnion`, a datatype with two facets, escaped characters in a lexical form,
a lexical form that is not in canonical form (`"007"^^xsd:integer`), a full
IRI with a percent-encoded space, and `HasKey` with an empty group and
with both groups:

```json
{"owlJson":"1","prefixes":{"":"http://example.org/tricky#","dct":"http://purl.org/dc/terms/"},"ontology":"<http://example.org/tricky>","version":"<http://example.org/tricky/2026-12-19>","imports":["<http://example.org/base>","<http://example.org/units>"],"annotations":[{"Annotation":["rdfs:label",{"Literal":["Tricky cases","@en"]}]},{"Annotation":["dct:creator","_:author"]}]}
{"Class":":Person","annotations":[{"Annotation":["rdfs:comment",{"Literal":["Declared for the tests.","xsd:string"]}],"annotations":[{"Annotation":["dct:source","<https://www.w3.org/TR/owl2-syntax/>"],"annotations":[{"Annotation":["rdfs:comment",{"Literal":["Three levels deep."]}]}]}]}]}
{"AnnotationAssertion":["rdfs:label","_:author",{"Literal":["مؤلف","@ar","rtl"]}]}
{"ClassAssertion":[":Person","_:author"]}
{"ObjectPropertyAssertion":[{"ObjectInverseOf":":hasChild"},"_:author",":Mary"]}
{"SubObjectPropertyOf":[{"ObjectPropertyChain":[{"ObjectInverseOf":":hasChild"},":hasSibling"]},":hasNiblingParent"]}
{"DisjointUnion":[":Parent",":Mother",":Father"]}
{"SubClassOf":[":Parent",{"ObjectMinCardinality":["1",":hasChild"]}]}
{"SubClassOf":[":Census",{"ObjectExactCardinality":["18446744073709551616",":counts",":Person"]}]}
{"SubClassOf":[":Taller",{"DataSomeValuesFrom":[":heightA",":heightB",":greaterThan"]}]}
{"SubClassOf":[":Comparable",{"DataAllValuesFrom":[":heightA",":heightB",{"DataUnionOf":[":greaterThan",{"DataComplementOf":":lessThan"}]}]}]}
{"DatatypeDefinition":[":Code",{"DatatypeRestriction":["xsd:string","xsd:length",{"Literal":["3","xsd:integer"]},"xsd:pattern",{"Literal":["[0-9]+"]}]}]}
{"DataPropertyAssertion":[":note",":Mary",{"Literal":["line one\nline two \"quoted\" \t"]}]}
{"DataPropertyAssertion":[":code",":Mary",{"Literal":["007","xsd:integer"]}]}
{"AnnotationAssertion":["rdfs:seeAlso","<http://example.org/tricky#with%20space>","<urn:isbn:0451450523>"]}
{"HasKey":[":Person",[],[":hasSSN"]]}
{"HasKey":[":Account",[":heldBy",{"ObjectInverseOf":":issued"}],[":number"]]}
```

## Import locations

The file [examples/import-locations.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/import-locations.owj)
has one import with a relative, an `s3:` and an `https:` location, and one import with only
its IRI (see *Import entries*):

```json
{"owlJson":"1","prefixes":{"":"http://example.org/people#"},"ontology":"<http://example.org/people>","imports":[["<http://example.org/units>","units.ttl","s3://example-bucket/onto/units.ttl","https://example.org/files/units.ttl"],"<http://example.org/base>"]}
{"Class":":Person"}
```

## Named graphs

The named-graph example [examples/graph-extension.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/graph-extension.owj)
is shown in *Named-graph extension*.

## Invalid documents

Each file in [examples/invalid/](https://github.com/legra-ai/owl-json-codec/blob/main/examples/invalid) must be rejected. The
file name starts with the expected error code:

| File | Error |
| --- | --- |
| `E01-missing-header.owj` | `E01` |
| `E03-version.owj` | `E03` |
| `E05-annotations-on-expression.owj` | `E05` |
| `E05-old-header-names.owj` | `E05` |
| `E05-old-type-header.owj` | `E05` |
| `E05-unknown-member.owj` | `E05` |
| `E06-entity-object-in-expression.owj` | `E06` |
| `E06-old-literal-object.owj` | `E06` |
| `E06-old-type-axiom.owj` | `E06` |
| `E06-unknown-construct.owj` | `E06` |
| `E07-late-construct-key.owj` | `E07` |
| `E07-missing-construct-key.owj` | `E07` |
| `E08-array-for-single-argument.owj` | `E08` |
| `E08-empty-key.owj` | `E08` |
| `E08-empty-literal.owj` | `E08` |
| `E08-literal-not-an-array.owj` | `E08` |
| `E08-too-few-arguments.owj` | `E08` |
| `E08-too-many-arguments.owj` | `E08` |
| `E08-unpaired-facet.owj` | `E08` |
| `E10-datatype-not-an-iri.owj` | `E10` |
| `E10-location-as-import-iri.owj` | `E10` |
| `E12-bad-direction.owj` | `E12` |
| `E12-direction-after-datatype.owj` | `E12` |
| `E12-direction-without-language.owj` | `E12` |
| `E12-empty-language-tag.owj` | `E12` |
| `E12-lang-string-without-language.owj` | `E12` |
| `E13-numeric-cardinality.owj` | `E13` |
| `E18-second-construct-key.owj` | `E18` |
| `E20-undeclared-graph.owj` | `E20` |
| `E25-data-range-arity.owj` | `E25` |
| `E26-empty-import-entry.owj` | `E26` |
| `E26-import-without-location.owj` | `E26` |
| `E26-location-in-angle-brackets.owj` | `E26` |
| `E26-location-not-a-string.owj` | `E26` |
