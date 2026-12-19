The canonical form gives each ontology document exactly one byte sequence, so
that two documents are structurally equivalent (structural specification,
§3.5) exactly when their canonical forms are byte-identical. Its intended uses
are diffing and content hashing. The hash algorithm is chosen by the
application and is not defined here.

A canonical writer produces the line form with these rules applied, in order:

1. **Full IRIs, no locations.** Every IRI reference is written in full, as `<…>`. The
   header has no `prefixes` member. Prefix choice therefore never affects the
   hash. Every entry of `imports` is the import IRI alone:
   `["<…>", "units.ttl"]` becomes `"<…>"`. Locations are retrieval hints, so
   moving a file does not change the hash.
2. **Literals.** Leave out the second item when it is the datatype `xsd:string`:
   `["abc", "xsd:string"]` becomes `["abc"]`. Write a `rdf:PlainLiteral` value
   as the corresponding lexical form and language tag, or as the lexical form
   alone when it has no language tag. Write the language tag in lower case:
   language tags compare without regard to case. The lexical form is not
   changed.
3. **Defaults.** Leave out the filler of an object cardinality when it is
   `owl:Thing`, and of a data cardinality when it is `rdfs:Literal`.
4. **Sets.** Sort the arguments that form a set in the structural
   specification, and remove duplicates. The sort key of an element is the
   UTF-8 byte sequence of its own canonical JSON (rule 7). If removing
   duplicates leaves fewer elements than the construct's minimum, repeat the
   least element until the minimum is reached: `DisjointClasses(:A :A)` keeps
   two elements. The sets are:
   - all arguments of `EquivalentClasses`, `DisjointClasses`,
     `ObjectIntersectionOf`, `ObjectUnionOf`, `ObjectOneOf`,
     `EquivalentObjectProperties`, `DisjointObjectProperties`,
     `InverseObjectProperties`, `EquivalentDataProperties`,
     `DisjointDataProperties`, `SameIndividual`, `DifferentIndividuals`,
     `DataIntersectionOf`, `DataUnionOf` and `DataOneOf`;
   - the arguments of `DisjointUnion` after the first;
   - each of the two lists of `HasKey`, separately;
   - the facet and value pairs of `DatatypeRestriction`. A pair moves as a
     unit, and its sort key is that of the two-element array `[F, lt]`;
   - `annotations`, in the header and elsewhere, and the header's `imports`.

   All other arguments keep their positions. In particular, the members of
   `ObjectPropertyChain` and the properties of `DataSomeValuesFrom` and
   `DataAllValuesFrom` are ordered lists.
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

## Member order under JCS

JCS and the rule that the construct key comes first agree, without any
exception to RFC 8785. Every construct name starts with an uppercase ASCII
letter (U+0041 to U+005A). The only other members of a construct object,
`annotations` and `graph`, start with a lowercase letter (U+0061 to U+007A).
JCS compares UTF-16 code units, so it always puts the construct key first, then
`annotations`, then `graph`. Any future member of a construct object MUST keep
this property. The repository's validation script checks it for every construct
in the schemas.

A literal object has one member, so it has no order. A header line has no
ordering requirement, so JCS applies to it without conflict.
