# Canonical form

The canonical form gives each ontology document exactly one byte sequence, so
that two documents are structurally equivalent (structural specification,
§3.5) exactly when their canonical forms are byte-identical. Its intended uses
are diffing and content hashing. The hash algorithm is chosen by the
application and is not defined here.

A canonical writer produces the line form with these rules applied, in order:

1. **Full IRIs.** Every IRI reference is written in full, as `<…>`. The
   header has no `prefixes` member. Prefix choice therefore never affects the
   hash.
2. **Literals.** Leave out `datatype` when it is `xsd:string`. Write a
   `rdf:PlainLiteral` value as the corresponding `lexicalForm` and `langTag`,
   or as an `xsd:string` literal when it has no language tag. Write `langTag`
   in lower case: language tags compare without regard to case. The
   `lexicalForm` is not changed.
3. **Defaults.** Leave out `classExpression` when it is `owl:Thing` on the
   object cardinalities. Leave out `dataRange` when it is `rdfs:Literal` on
   the data cardinalities. Leave out every optional member whose association
   is empty.
4. **Sets.** Sort every array whose association is a set in the structural
   specification, and remove duplicate elements. The sort key of an element is
   the UTF-8 byte sequence of its own canonical JSON (rule 7). If removing
   duplicates leaves fewer elements than the construct's minimum arity,
   repeat the least element until the minimum is reached. For example,
   `DisjointClasses(:A :A)` keeps two elements.
   The set-valued associations are: `classExpressions`,
   `disjointClassExpressions`, `objectPropertyExpressions` (except in
   `ObjectPropertyChain`), `dataPropertyExpressions` of the n-ary property
   axioms and of `HasKey`, `individuals`, `dataRanges`, `literals`,
   `restrictions`, `directlyImportsDocuments`, `ontologyAnnotations`,
   `axiomAnnotations` and `annotationAnnotations`. The following are lists,
   and keep their order: the chain of `ObjectPropertyChain`, and the
   `dataPropertyExpressions` of `DataSomeValuesFrom` and
   `DataAllValuesFrom`, whose order fixes the arity of the data range.
5. **Anonymous individuals.** Rename labels to `_:b0`, `_:b1`, … in order of
   first occurrence in the document after the other rules are applied. To
   avoid a dependency on the old labels, sort first with every label replaced
   by `_:`, then number, then sort again. A canonical writer MAY reject a
   document in which this leaves the result ambiguous: two anonymous
   individuals that cannot be told apart. Comparing such documents is a graph
   isomorphism problem, which this format does not solve. It then fails with
   error `E23`.
6. **Axioms.** Sort the axiom lines by the UTF-8 bytes of their canonical
   JSON, and remove duplicate lines. Two axioms that differ only in their
   annotations are different axioms, as they are structurally.
7. **JSON.** Serialize every line, header included, with the JSON
   Canonicalization Scheme ([RFC 8785](https://www.rfc-editor.org/rfc/rfc8785)).
   JCS sorts object members by their UTF-16 code units, leaves no
   insignificant whitespace, and fixes string escaping. OWL/JSON contains no
   JSON numbers, so the JCS number rules never apply. End each line with one
   U+000A, including the last.
8. **Header.** The `extensions` array, when present, is sorted.

The canonical form of a pretty document is the canonical form of the
equivalent line document.
