# Worked examples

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
Selected lines, each a complete line of the line form:

```json
{"owlJson":"1","type":"Ontology","prefixes":{"":"http://example.com/owl/families/","otherOnt":"http://example.org/otherOntologies/families/"},"ontologyIRI":"<http://example.com/owl/families>","directlyImportsDocuments":["<http://example.org/otherOntologies/families.owl>"]}
{"type":"Declaration","entity":{"type":"NamedIndividual","entityIRI":":John"}}
{"type":"AnnotationAssertion","annotationProperty":"rdfs:comment","annotationSubject":":Person","annotationValue":{"type":"Literal","lexicalForm":"Represents the set of all people."}}
{"type":"Declaration","entity":{"type":"Datatype","entityIRI":":toddlerAge"}}
{"type":"SubObjectPropertyOf","subObjectPropertyExpression":{"type":"ObjectPropertyChain","objectPropertyExpressions":[":hasParent",":hasParent"]},"superObjectPropertyExpression":":hasGrandparent"}
{"type":"InverseObjectProperties","objectPropertyExpression1":":hasParent","objectPropertyExpression2":":hasChild"}
{"type":"EquivalentDataProperties","dataPropertyExpressions":[":hasAge","otherOnt:age"]}
{"type":"SubClassOf","subClassExpression":":Woman","superClassExpression":":Person"}
{"type":"SubClassOf","subClassExpression":":Teenager","superClassExpression":{"type":"DataSomeValuesFrom","dataPropertyExpressions":[":hasAge"],"dataRange":{"type":"DatatypeRestriction","datatype":"xsd:integer","restrictions":[{"type":"FacetRestriction","constrainingFacet":"xsd:minExclusive","restrictionValue":{"type":"Literal","lexicalForm":"12","datatype":"xsd:integer"}},{"type":"FacetRestriction","constrainingFacet":"xsd:maxInclusive","restrictionValue":{"type":"Literal","lexicalForm":"19","datatype":"xsd:integer"}}]}}}
{"type":"SubClassOf","subClassExpression":":Man","superClassExpression":":Person","axiomAnnotations":[{"type":"Annotation","annotationProperty":"rdfs:comment","annotationValue":{"type":"Literal","lexicalForm":"States that every man is a person."}}]}
{"type":"SubClassOf","subClassExpression":{"type":"ObjectIntersectionOf","classExpressions":[{"type":"ObjectOneOf","individuals":[":Mary",":Bill",":Meg"]},":Female"]},"superClassExpression":{"type":"ObjectIntersectionOf","classExpressions":[":Parent",{"type":"ObjectMaxCardinality","cardinality":"1","objectPropertyExpression":":hasChild"},{"type":"ObjectAllValuesFrom","objectPropertyExpression":":hasChild","classExpression":":Female"}]}}
{"type":"HasKey","classExpression":":Person","objectPropertyExpressions":[],"dataPropertyExpressions":[":hasSSN"]}
{"type":"DatatypeDefinition","datatype":":personAge","dataRange":{"type":"DatatypeRestriction","datatype":"xsd:integer","restrictions":[{"type":"FacetRestriction","constrainingFacet":"xsd:minInclusive","restrictionValue":{"type":"Literal","lexicalForm":"0","datatype":"xsd:integer"}},{"type":"FacetRestriction","constrainingFacet":"xsd:maxInclusive","restrictionValue":{"type":"Literal","lexicalForm":"150","datatype":"xsd:integer"}}]}}
{"type":"ClassAssertion","classExpression":{"type":"ObjectExactCardinality","cardinality":"5","objectPropertyExpression":":hasChild"},"individual":":John"}
{"type":"NegativeObjectPropertyAssertion","objectPropertyExpression":":hasDaughter","sourceIndividual":":Bill","targetIndividual":":Susan"}
{"type":"SameIndividual","individuals":[":John","otherOnt:JohnBrown"]}
```

Each of these lines corresponds to a Functional-Syntax axiom of the Primer,
in the same order. For example,
`SubClassOf( Annotation( rdfs:comment "States that every man is a person." ) :Man :Person )`
becomes the `SubClassOf` line with an `axiomAnnotations` member,
`ClassAssertion( ObjectExactCardinality( 5 :hasChild ) :John )` becomes the
line whose cardinality has no `classExpression`, and
`HasKey( :Person () ( :hasSSN ) )` keeps its empty object-property group as
an empty array.

The pretty form of the same document starts like this:

```json
{
  "owlJson": "1",
  "type": "Ontology",
  "prefixes": {
    "": "http://example.com/owl/families/",
    "otherOnt": "http://example.org/otherOntologies/families/"
  },
  "ontologyIRI": "<http://example.com/owl/families>",
  "directlyImportsDocuments": [
    "<http://example.org/otherOntologies/families.owl>"
  ],
  "axioms": [
    {
      "type": "Declaration",
      "entity": {
        "type": "NamedIndividual",
        "entityIRI": ":John"
      }
    },
    {
      "type": "Declaration",
      "entity": {
        "type": "NamedIndividual",
        "entityIRI": ":Mary"
      }
    },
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
beyond 2^64, an n-ary data restriction, escaped characters in a lexical form,
a lexical form that is not in canonical form (`"007"^^xsd:integer`), a full
IRI with a percent-encoded space, and `HasKey` with an empty group:

```json
{"owlJson":"1","type":"Ontology","prefixes":{"":"http://example.org/tricky#","dct":"http://purl.org/dc/terms/"},"ontologyIRI":"<http://example.org/tricky>","versionIRI":"<http://example.org/tricky/2026-12-17>","directlyImportsDocuments":["<http://example.org/base>","<http://example.org/units>"],"ontologyAnnotations":[{"type":"Annotation","annotationProperty":"rdfs:label","annotationValue":{"type":"Literal","lexicalForm":"Tricky cases","langTag":"en"}},{"type":"Annotation","annotationProperty":"dct:creator","annotationValue":"_:author"}]}
{"type":"Declaration","entity":{"type":"Class","entityIRI":":Person"},"axiomAnnotations":[{"type":"Annotation","annotationProperty":"rdfs:comment","annotationValue":{"type":"Literal","lexicalForm":"Declared for the tests.","datatype":"xsd:string"},"annotationAnnotations":[{"type":"Annotation","annotationProperty":"dct:source","annotationValue":"<https://www.w3.org/TR/owl2-syntax/>","annotationAnnotations":[{"type":"Annotation","annotationProperty":"rdfs:comment","annotationValue":{"type":"Literal","lexicalForm":"Three levels deep."}}]}]}]}
{"type":"AnnotationAssertion","annotationProperty":"rdfs:label","annotationSubject":"_:author","annotationValue":{"type":"Literal","lexicalForm":"مؤلف","langTag":"ar","direction":"rtl"}}
{"type":"ClassAssertion","classExpression":":Person","individual":"_:author"}
{"type":"ObjectPropertyAssertion","objectPropertyExpression":{"type":"ObjectInverseOf","objectProperty":":hasChild"},"sourceIndividual":"_:author","targetIndividual":":Mary"}
{"type":"SubObjectPropertyOf","subObjectPropertyExpression":{"type":"ObjectPropertyChain","objectPropertyExpressions":[{"type":"ObjectInverseOf","objectProperty":":hasChild"},":hasSibling"]},"superObjectPropertyExpression":":hasNiblingParent"}
{"type":"SubClassOf","subClassExpression":":Parent","superClassExpression":{"type":"ObjectMinCardinality","cardinality":"1","objectPropertyExpression":":hasChild"}}
{"type":"SubClassOf","subClassExpression":":Census","superClassExpression":{"type":"ObjectExactCardinality","cardinality":"18446744073709551616","objectPropertyExpression":":counts","classExpression":":Person"}}
{"type":"SubClassOf","subClassExpression":":Taller","superClassExpression":{"type":"DataSomeValuesFrom","dataPropertyExpressions":[":heightA",":heightB"],"dataRange":":greaterThan"}}
{"type":"DataPropertyAssertion","dataPropertyExpression":":note","sourceIndividual":":Mary","targetValue":{"type":"Literal","lexicalForm":"line one\nline two \"quoted\"\t"}}
{"type":"DataPropertyAssertion","dataPropertyExpression":":code","sourceIndividual":":Mary","targetValue":{"type":"Literal","lexicalForm":"007","datatype":"xsd:integer"}}
{"type":"AnnotationAssertion","annotationProperty":"rdfs:seeAlso","annotationSubject":"<http://example.org/tricky#with%20space>","annotationValue":"<urn:isbn:0451450523>"}
{"type":"HasKey","classExpression":":Person","objectPropertyExpressions":[],"dataPropertyExpressions":[":hasSSN"]}
```

The named-graph example [examples/graph-extension.owj](https://github.com/legra-ai/owl-json-codec/blob/main/examples/graph-extension.owj)
is shown in [Named-graph extension](#named-graph-extension).

## Invalid documents

Each file in [examples/invalid/](https://github.com/legra-ai/owl-json-codec/blob/main/examples/invalid) must be rejected. The
file name gives the expected error code:

| File | Error |
| --- | --- |
| `E01-missing-header.owj` | `E01` |
| `E03-version.owj` | `E03` |
| `E05-unknown-member.owj` | `E05` |
| `E08-arity.owj` | `E08` |
| `E12-literal-lang-and-datatype.owj` | `E12` |
| `E13-numeric-cardinality.owj` | `E13` |
| `E20-undeclared-graph.owj` | `E20` |
