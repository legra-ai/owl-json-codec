The canonical form gives each ontology document exactly one byte sequence, so
that two documents are structurally equivalent (structural specification, §3.5)
exactly when their canonical forms are byte-identical. Documents with named
graphs must also declare the same extensions and hold each axiom in the same
graph. The canonical form is meant for diffing and content hashing. The
algorithm for hashing a canonical document is chosen by the application and is
not defined here. The canonical form itself uses SHA-256 in one place, to label anonymous
individuals, and that choice is fixed.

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
   changed. An invalid `rdf:PlainLiteral`, whose lexical form has no `@` or has
   something other than a language tag after the last `@`, has no corresponding
   form. It is written unchanged, with its datatype.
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
5. **Anonymous individuals.** Replace every label by the canonical label that
   *Labelling anonymous individuals* defines, `_:b0`, `_:b1`, … Then sort the
   sets of rule 4 again, because the new labels are part of the sort keys.
6. **Axioms.** Sort the axiom lines by the UTF-8 bytes of their canonical
   JSON, and remove duplicate lines. Two axioms that differ only in their
   annotations are different axioms, as they are structurally.
7. **JSON.** Serialize every line, header included, with the JSON
   Canonicalization Scheme ([RFC 8785](https://www.rfc-editor.org/rfc/rfc8785)).
   JCS sorts object members by their UTF-16 code units, leaves no
   insignificant whitespace, and fixes string escaping. OWL/JSON contains no
   JSON numbers, so the JCS number rules never apply. End each line with one
   U+000A, including the last.
8. **Header.** The `extensions` array, when present, is sorted. It is kept even
   when no axiom uses the extension.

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

## Labelling anonymous individuals

The label of an anonymous individual carries no meaning, so the canonical
label must follow from what the document says about the individual. The method
is that of [RDF Dataset Canonicalization](https://www.w3.org/TR/rdf-canon/)
(RDFC-1.0), applied to the lines of a document instead of RDF quads. In short:

1. Hash the lines that mention each individual. Most individuals get a hash of
   their own, and their labels follow from the order of the hashes.
2. For the others, also hash what is said about their neighbours, the
   neighbours of those, and so on.
3. Where the order in which neighbours are visited is not determined, try every
   order and keep the least result.

### Definitions

- The **lines** are the header and the distinct axioms after rules 1 to 4 and
  8, still with the labels of the document. Duplicates are removed here, before
  any label is replaced, and never later.
- A line **mentions** an individual when the label occurs anywhere in it: as an
  argument, inside an expression, or in an annotation at any depth. `graph` is
  part of the line, and so the lines of all graphs count. A graph name is an
  IRI and never an anonymous individual.
- The **substituted text** of a line replaces every label by a token, sorts the
  sets of rule 4 again by the resulting bytes, without removing equal elements,
  and serializes the line by rule 7, without the line feed. A token is a JSON
  string in the place of the label. An individual that occurs several times in
  a line gets the same token each time.
- The **digest** of a list of strings is the SHA-256 hash of their UTF-8 bytes,
  each string followed by one U+000A. It is written as 64 lowercase hexadecimal
  digits.
- All sorting is by UTF-8 bytes. That is also the order of code points.

These are the tokens:

| Token | Stands for |
| --- | --- |
| `_:a` | the individual that is being hashed |
| `_:z` | any other individual, in a first-degree hash |
| `_:y` | the neighbour whose related hash is computed |
| `_:b` and a number | an individual with a canonical label |
| `_:t` and a number | an individual with a temporary label |
| `_:h` and a digest | an individual without either label, by its first-degree hash |

### First-degree hash

The first-degree hash of an individual *x* is the digest of the sorted
substituted texts of all lines that mention *x*. The token of *x* is `_:a`, and
the token of every other individual is `_:z`.

For example, `_:p` in the two lines

```json
{"ClassAssertion":["<http://example.org/Person>","_:p"]}
{"DifferentIndividuals":["_:q","_:p","_:r"]}
```

has as its first-degree hash the SHA-256 hash of these two lines, each with its
line feed:

```json
{"ClassAssertion":["<http://example.org/Person>","_:a"]}
{"DifferentIndividuals":["_:a","_:z","_:z"]}
```

### Order of labels

Canonical labels are `_:b0`, `_:b1`, … in the order in which they are issued.

1. Compute the first-degree hash of every individual.
2. Go through the first-degree hashes that belong to exactly one individual, in
   sorted order, and issue a canonical label to that individual. All other
   individuals are **tied**.
3. Divide the tied individuals into **clusters**: two tied individuals that one
   line mentions are in the same cluster, and so are individuals connected
   through a chain of such pairs.
4. For each cluster, take the least first-degree hash in it. Every member with
   that hash is a **start**. For each start, give it the temporary label `_:t0`
   and compute its neighbour hash. Keep the least neighbour hash, with the
   temporary labels that were issued for it. By then every member of the
   cluster has one.
5. Sort the clusters by their least first-degree hash, then by the neighbour
   hash that was kept. Go through them in that order, and issue canonical
   labels to the members of each in the order of their temporary labels.

When two starts or two clusters are equal in this order, take either first.
*Why ties do no harm* shows that the bytes are the same.

### Neighbour hash

The neighbour hash of an individual *x* depends on the temporary labels issued
so far, and computing it issues more of them. *x* itself has one already. In
all substituted texts of this section the token of *x* is `_:a`, and every other
individual has the token `_:b…`, `_:t…` or `_:h…`, whichever applies first.
Temporary labels are numbered `_:t0`, `_:t1`, … within one start.

1. Start a list *D* with the sorted substituted texts of all lines that mention
   *x*.
2. The **open neighbours** of *x* are the other individuals in those lines that
   have neither a canonical nor a temporary label. The **related hash** of an
   open neighbour *y* is the digest of a list: first the first-degree hash of
   *y*, then the sorted substituted texts of the lines that mention both *x*
   and *y*, with the token `_:y` for *y*.
3. Group the open neighbours by related hash. The groups and all related hashes
   are settled now, before any further label is issued. For each group, in the
   order of the related hashes:
   1. For every order of the members of the group, compute a **path**. Each path
      starts from the same temporary labels, those issued before this group:
      - Begin with an empty string.
      - For each member in turn: if it has no temporary label, issue the next
        one and remember the member. Append its temporary label.
      - For each remembered member in turn: compute its neighbour hash, which
        may issue more temporary labels. Append its temporary label, `<`, the
        neighbour hash and `>`.
   2. Keep the least path, with the temporary labels that were issued for it.
      When several orders give that path, keep any one of them.
   3. Append the related hash and the path to *D*, as two strings.
4. The neighbour hash is the digest of *D*.

A member of a later group may get its temporary label while an earlier group is
processed. It then stays in its group, but it is not visited again.

### Why ties do no harm

*This section is a note. It argues that the method gives one result for every
order and labelling of the same document. It assumes, as every use of a hash
does, that SHA-256 has no collisions.*

A renaming of the individuals that leaves the set of lines unchanged is called
a **symmetry**. Two people about whom a document says only that they are a
`:Person` have a symmetry that exchanges them. If two choices differ only by a
symmetry, then everything computed after them differs only by that symmetry,
and since the symmetry maps the set of lines to itself, the final bytes are
equal. So it is enough to show that whenever the method allows a free choice,
the choices differ by a symmetry.

- **Paths.** Let two orders of a group give the same path. Match the individuals
  with the same temporary label. The path contains, through the nested hashes,
  the texts of step 1 for every individual that got a label on the way, because
  each of these is visited once. Take any line that mentions one of
  them, and among those the one visited last. When it was visited, every
  other individual in the line had a label, so the text of step 1 shows the line
  completely. The same line, under the matching, therefore exists for
  the other order. Both orders label the same individuals: everything connected
  to the group without passing through an individual that was labelled before.
  The matching is thus a symmetry that keeps every earlier label in place.
- **Starts.** Two starts of a cluster with the same neighbour hash match in the
  same way. Every member of the cluster is labelled, so the matching covers it,
  and individuals outside the cluster stay in place.
- **Clusters.** Two clusters with equal hashes match member by member. No line
  mentions tied individuals of two clusters, so exchanging the two clusters
  is a symmetry.

Everything else depends only on the lines, on hashes and on sorted order, never
on a label in the input or on the order of the input. In the other direction,
canonical labels are distinct, so equal canonical forms mean equal lines up to
a renaming.

The argument needs complete lines. A hash that recorded only which *pairs* of
individuals occur together, as is enough for an RDF triple, would lose
information for `DifferentIndividuals` with three members, and could treat two
different ontologies as a tie.

### Limits on work

Trying every order takes time that grows with the factorial of the group size.
Such inputs are rare, but an attacker can construct them; RDFC-1.0
[calls them poison](https://www.w3.org/TR/rdf-canon/#dataset-poisoning).

- A canonical writer MUST limit the work, and SHOULD limit the memory, that it
  spends on tied individuals. It chooses the limits and what they count, and
  SHOULD make them configurable.
- When a limit is exceeded, it MUST fail with error `E23` and MUST NOT produce
  output. It MUST NOT fall back to another labelling.
- A limit never changes the result: the outcome is the canonical form
  defined here or an error. Two writers with different limits can disagree
  about whether they succeed, but never about the bytes.
- A writer MUST NOT fail with `E23` merely because individuals are tied.
  Identical individuals that have no tied neighbours need no paths at all.
- A writer MAY skip work whose outcome is known. If exchanging two members
  of a group is a symmetry, for example, orders that differ only in those two
  give the same path, and one of them is enough.

A document that fails with `E23` is still a valid document. The code says that
this writer did not compute its canonical form.

### Labels

The labels keep the pattern `_:b0`. RDFC-1.0 writes `_:c14n0`. That
pattern is not used here because it would suggest that the labels are those
that RDFC-1.0 gives to the RDF graph of the ontology, and they are not: the
hashed texts differ, so the numbers differ. A label is only
meaningful within its document. A small change to an ontology can renumber
other individuals, as in RDFC-1.0.

### Comparison with RDFC-1.0

The alternative is to map the ontology to RDF by the
[Mapping to RDF Graphs](https://www.w3.org/TR/owl2-mapping-to-rdf/) and to run
RDFC-1.0 itself.

| | Mapping to RDF and RDFC-1.0 | This method |
| --- | --- | --- |
| Status | W3C Recommendation, reviewed, with a test suite | defined here, with the test vectors below |
| Implementations | libraries in several languages | the reference script and the Rust crate |
| Hash shared with RDF tools | yes, for the same RDF graph | no |
| Result | N-Quads, from which the axioms must be rebuilt | OWL/JSON lines |
| Blank nodes to label | also those of class expressions, lists, annotated axioms, negative assertions and *n*-ary axioms | anonymous individuals only |
| Documents without anonymous individuals | still need labelling for those structures | a sort, no hashing |
| Equal results mean | equal RDF graphs | equal structure |

Reusing the Recommendation unchanged would be the better choice if the aim were
to hash the RDF graph. It does not fit the canonical form for three reasons:

- The mapping can give one graph for different structures. It splits an
  `EquivalentClasses` axiom with three operands into two pairs, for example, so
  equal graphs do not prove structural equivalence.
- Every restriction, list and annotated axiom becomes one or more blank nodes.
  Two axioms that contain the same list or nested class expression then have
  tied nodes, so ordinary ontologies without any anonymous individual would need
  the expensive part of the algorithm.
- Labels of RDF blank nodes would have to be carried back to individuals, which
  needs a mapping in both directions in every canonical writer.

The differences from RDFC-1.0 follow from the lines. An RDF quad has at
most three blank nodes, in fixed positions. RDFC-1.0 therefore records a
neighbour by its position and predicate. An axiom can mention any number of
individuals, in sets, nested expressions and annotations, so this method
hashes whole lines, in which the position of each individual is visible. The
division into clusters gives the order that RDFC-1.0 has as well, and allows a
writer to hold one cluster in memory at a time.

The price is that this method has not had the review that RDFC-1.0 had. The
note above and the reference script, which compares its results with an exhaustive
search on small random documents, are the evidence for it.

### Test vectors

The directory `examples/canonical/` has a document and its expected canonical
form for each case. They are shown in full on the
[canonical examples](https://legra-ai.github.io/owl-json-codec/docs/canonical-examples/)
page. `scripts/canonical_reference.py` generates the expected bytes. It follows
this section literally and shares no code with the Rust crate.

| Document | What it tests |
| --- | --- |
| `neighbours` | two parents that differ only through their children |
| `chain` | two chains that differ only four steps away |
| `cycle-of-six`, `two-cycles-of-three` | the same first-degree hashes, but different ontologies |
| `twins` | individuals that nothing tells apart |
| `sets` | three individuals in one set, individuals in nested expressions, and one individual twice |
| `annotations` | individuals in nested annotations and in the header |
| `graphs` | individuals that differ only through the graph of an axiom |
| `petersen` | ten individuals in a symmetric network, where many orders must be tried |
| `poison` | 12! orders: a writer gives the canonical form or `E23`, and nothing else |
