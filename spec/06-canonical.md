The canonical form gives each ontology document exactly one byte sequence, so
that two documents are structurally equivalent (structural specification, §3.5)
exactly when their canonical forms are byte-identical. Documents with named
graphs must also declare the same extensions and hold each axiom in the same
graph. The canonical form is meant for diffing and content hashing. The
algorithm for hashing a canonical document is chosen by the application and is
not defined here. The canonical form itself uses SHA-256 in one place, to label
anonymous individuals, and that choice is fixed.

A canonical writer produces the line form with these rules applied, in order:

1. **Full IRIs, no locations.** Every IRI reference is written in full, as `<…>`. The
   header has no `prefixes` member. Prefix choice therefore never affects the
   hash. Every entry of `imports` is the import IRI alone:
   `["<…>", "units.ttl"]` becomes `"<…>"`. Locations are retrieval hints, so
   moving a file does not change the hash.
2. **Literals.** Leave out the second item when it is the datatype `xsd:string`:
   `["abc", "xsd:string"]` becomes `["abc"]`. Write a `rdf:PlainLiteral` value
   as the literal that a reader takes it for, by the rules in *Literals*:
   `"tea@en"` becomes `["tea", "@en"]`, and `"tea@"` and `"tea"` both become `["tea"]`.
   So the canonical form never has a literal with this datatype. *Literals* defines
   what a language tag is: a well-formed tag, whether or not its subtags are
   registered. So `"a@x-a"` becomes `["a", "@x-a"]`, but `"a@x"`, `"a@en-"` and
   `"a@not a tag"` become plain strings, with all of their text. Write the language tag
   in lower case: language tags compare without regard to case. A value of any other
   datatype is written with its lexical form and datatype unchanged, also when the
   lexical form is not valid for that datatype, such as `["tea", "xsd:integer"]`.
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
label must follow from what the document says about the individual. In short:

1. Hash the lines that mention each individual. Most individuals get a hash of
   their own, and their labels follow from the order of the hashes.
2. Divide the others into parts that no line connects. Hash each part on its own,
   with everything that hangs off it, and sort the parts by their hashes. Equal
   hashes mean that the parts are interchangeable, so either may come first.
3. Only where individuals are tangled, as in a ring, is there nothing to begin
   with. Then try each of the candidates as the beginning and keep the least
   result.

Ordinary look-alikes, such as a hundred contacts of one person, never need step 3.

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
  digits. The digest of the empty list is that of zero bytes, and the digest of
  one string is that of a list with only this string.
- All sorting is by UTF-8 bytes. That is also the order of code points. A sorted
  list of strings keeps equal strings: their number counts.

These are the tokens:

| Token | Stands for |
| --- | --- |
| `_:a` | the one individual that a line is a note of (*Hash of a part*) |
| `_:z` | any other individual without a token of its own |
| `_:b` and a number | an individual with a canonical label |
| `_:p` and a number | an individual that is fixed while a part is hashed |
| `_:h` and a digest | an individual that was folded into a line, by its hash |

### View of a line

The **view** that an individual *x* has of a line says what the line is and where
*x* stands in it. It is used where several individuals of a line still look alike.
In the substituted text for a view, all of them have the token `_:z`, *x*
included. The view is the digest of this text, followed by the **positions** of
*x*, each as a space and a decimal number without leading zeros.

To find the positions, number the tokens of the substituted text from 0, from left
to right. Tokens of all kinds count. The positions of *x* are the numbers of the
tokens that stand for *x*, in ascending order.

Sets need one more rule, because equal elements of a set can stand in any order,
at any depth. Put them in the order that gives *x* the **least list** of
positions. Compare two lists number by number; when one list is the beginning of
the other, the longer list is the lesser one. This order is chosen for each
individual on its own, and only to find its positions.

For example, the axiom

```json
{"DisjointClasses":[{"ObjectOneOf":["_:p","_:q"]},{"ObjectOneOf":["_:r","_:p"]},{"ObjectOneOf":["_:s","_:t"]}]}
```

has this substituted text, in which all three sets are equal:

```json
{"DisjointClasses":[{"ObjectOneOf":["_:z","_:z"]},{"ObjectOneOf":["_:z","_:z"]},{"ObjectOneOf":["_:z","_:z"]}]}
```

Its digest *D* is
`825e4cb41595bb6f833a00d73567da13ad7e5dda464894017074816cc5863ac2`. `_:p` occurs
in two sets. With those in front, and with `_:p` in front in each, its positions
are 0 and 2, and its view is *D*` 0 2`. Each other individual can come first, so
its view is *D*` 0`.

A line is hashed once, however many individuals it mentions. An equivalent but
costlier definition would write the whole text once for each individual, with
`_:a` for *x*. The two tell the same apart: given the substituted text and the
positions, mark the tokens at the positions, and sort the sets again. That is the
text with `_:a`. Conversely, that text gives the substituted text by replacing
`_:a`, and the positions, since they are defined by the marked text alone.

### First-degree hash

The first-degree hash of an individual *x* is the digest of the sorted views that
*x* has of all lines that mention it. No individual has a token of its own yet, so
all tokens are `_:z`.

For example, `_:p` in the two lines

```json
{"ClassAssertion":["<http://example.org/Person>","_:p"]}
{"DifferentIndividuals":["_:q","_:p","_:r"]}
```

has the views

```
0e0b8a910d61571eb91e65ddd6e420fa6e880616d8c2cacf0851d0036e7824fb 0
eee9f9c104406d25eefef492ddd4d49254d980c766eb20649504e93aa3faa760 0
```

Each is the digest of the line with `_:z` for all individuals, followed by
position 0. Their digest, in sorted order, is the first-degree hash.

### Order of labels

Canonical labels are `_:b0`, `_:b1`, … in the order in which they are issued.

1. Compute the first-degree hash of every individual.
2. Go through the first-degree hashes that belong to exactly one individual, in
   sorted order, and issue a canonical label to that individual. All other
   individuals are **tied**.
3. Divide the tied individuals into **parts**: two tied individuals that one line
   mentions are in the same part, and so are individuals connected through a chain
   of such pairs. The lines of a part are those that mention a member of it.
4. Compute the hash of each part, with no fixed individuals. This also puts its
   members in an order.
5. Sort the parts by their hashes. Go through them in that order, and issue
   canonical labels to the members of each in their order.

### Hash of a part

The hash of a part depends on the individuals that are **fixed** outside it. They
have the tokens `_:p0`, `_:p1`, … in the order in which they were fixed; *d* is
their number at the moment. An individual that is no longer fixed gives its number
back, so the next one that is fixed gets the same token. An individual with a
canonical label has that as its token.

At the start, every member of the part is **open**. Each member collects
**notes**, which are strings. The **hash of an individual** is the digest of its
sorted notes. A line is open as long as it mentions two or more open individuals.
A line that mentions one open individual *x*, now or later, is **settled**: the
digest of its substituted text, with `_:a` for *x*, becomes a note of *x*, and the
line is not used again.

Settle all lines that can be settled, and then apply the first of these rules that
applies. Repeat this until the part has a hash.

1. **No open individual is left**, and one line is left without a note. The hash
   of the part is the digest of the substituted text of that line.
2. **One open individual is left.** Its hash is the hash of the part.
3. **Fold ends into lines.** An **end** is an open individual that exactly one
   open line mentions, and that occurs exactly once in it. Give every end the
   token `_:h` followed by its hash. The ends are no longer open. Do this for all
   ends at once: compute the hashes first.
4. **Hang up leaves.** An open individual *y* is a **cut** when the open lines no
   longer connect all other open individuals once *y* is taken out. The groups
   that remain connected are the **branches** of *y*. A branch that contains no
   cut is a **leaf**. If any leaf of any cut of this part has just one member,
   consider only the leaves with one member; otherwise consider all. Each leaf is
   a part of its own. Its lines are the open lines that mention a member of it.
   Compute its hash with its cut *y* as the next fixed individual, `_:p`*d*. `+`
   followed by that hash becomes a note of *y*, and *y* is open again. The members
   of the leaf are no longer open, and the lines of the leaf are not used again.
5. **Try.** The **look** of an open individual *x* is the digest of a sorted list:
   its notes, and the views that it has of the open lines that mention it, with
   `_:z` for all open individuals. Group the open individuals by their looks. Take
   the smallest group, and among groups of the same size the one with the least
   look. Try each member *x* of it:
   - Fix *x* as `_:p`*d*. The open lines now divide the other open individuals
     into parts. Compute the hash of each, and add `+` followed by the hash to the
     notes of *x*.
   - The result of the try is the hash of *x* with these notes.
   - Undo the try before the next one: the individuals that were open are open
     again, without a token, the lines that were open are open again, and the
     notes that were added are gone.

   The hash of the part is the least result.

A part inside another part starts with the notes that its members have, and with
the open lines that mention its members. While it is hashed, the fixed individuals
are not open.

The **order** of a part starts with the individual of rule 2, or with the one
whose try gave the least result in rule 5. After an individual come the
individuals behind its notes, in the sorted order of the notes. Behind the note of
a line are the individuals that were folded into the line, in the order in which
their tokens stand in the text, each followed by those behind its own notes.
Behind `+` are the members of that part in their order. The order of a part that
ends with rule 1 is that of the individuals behind the line.

When two notes, two parts or two tries are equal, take either first. *Why ties do
no harm* shows that the bytes are the same.

### An example

Ann and Bob are both anonymous and tied, and each has two contacts:

```json
{"ObjectPropertyAssertion":["<e:knows>","_:ann","_:c1"]}
{"ObjectPropertyAssertion":["<e:knows>","_:ann","_:c2"]}
{"ObjectPropertyAssertion":["<e:knows>","_:bob","_:c3"]}
{"ObjectPropertyAssertion":["<e:knows>","_:bob","_:c4"]}
```

There are two parts, and in each the contacts are ends. A contact has no notes, so
its hash is the digest of the empty list. Each contact is folded into its line,
which then has one open individual. Ann has two notes, and so has Bob. All four
are the digest of this text:

```json
{"ObjectPropertyAssertion":["<e:knows>","_:a","_:he3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"]}
```

The parts have equal hashes, and nothing had to be tried. One of the two people
gets `_:b0` and that person's contacts `_:b1` and `_:b2`; the other gets `_:b3`.

### Why ties do no harm

*This section is a note. It argues that the method gives one result for every
order and labelling of the same document. It assumes, as every use of a hash does,
that SHA-256 has no collisions.*

A renaming of the individuals that leaves the set of lines unchanged is called a
**symmetry**. If two choices differ only by a symmetry, then everything computed
after them differs only by that symmetry, and since the symmetry maps the set of
lines to itself, the final bytes are equal. So it is enough to show two things:
whatever is not a free choice does not depend on the labels, and every free choice
is between things that a symmetry exchanges.

The first is direct. The rules refer only to lines, to tokens, to hashes and to
sorted order. Each rule is applied to all individuals that it fits at once, or to
every candidate in turn. The labels and the order of the input are never used.

For the second, say that a hash **accounts for** the individuals and the lines
that went into it: the hash of an individual for itself, for the lines and parts
in its notes, and for all that those account for. Every line of a part is
accounted for exactly once, because either it is settled once or rule 1 ends the
part with it. The **depth** of a part is the number of individuals that are fixed
while it is hashed, and the depth of a `+` string is that of its part.

The strings in the lists do not show how they were made, so three facts are needed
first.

> **Fact 1.** A part that ends with rule 1 and a part that ends with rule 2 or 5
> have different hashes.

The first is the digest of a text, which begins with `{`. The second is the hash
of an individual: the digest of no string at all, or of strings that begin with a
hexadecimal digit or `+`.

> **Fact 2.** The digest of a text and a `+` string are different strings.

One begins with `+` and the other does not.

> **Fact 3.** Equal `+` strings have the same depth.

This matters because `_:p`*d* is used again and again, and because a part starts
with notes that were made outside it, at a lower depth. Suppose that two equal `+`
strings have different depths, *e* and a lesser one. Equal digests mean equal
lists, down to the texts, so both strings unfold into the same finite tree of
strings. Let *x* be the individual that was fixed last for the string of depth
*e*, as `_:p`(*e*−1). The part was connected to *x* by a line, so the tree
contains a text with this token for *x*. In the other string, the same token in
the same text stands for an individual that was fixed at the same depth *e*. That
is deeper than the string itself, so the text is inside another `+` string *s* of
depth *e*, and *s* is inside the string that we started with. In the first string,
the text mentions *x* while it is fixed, so every `+` string between it and the
whole was made later than *x* was fixed, *s* included, and has a depth greater
than *e*. So *s* is again a `+` string with two different depths, *e* and a
greater one, and it is a proper part of the first. The same argument applies to
*s*, and so on without end. But the tree is finite.

> **Claim.** Let two hashes be equal, and let the individuals behind each `_:b…`
> be the same on both sides. Match the individual behind each `_:p…` on one side
> with the one behind the same token on the other. Then the individuals that the
> hashes account for can be matched one to one as well, such that the lines that
> they account for match, and the two orders match.

The proof is by the number of individuals accounted for. Equal digests mean equal
lists of strings, so it is enough to match equal strings.

- **A text.** `_:a` matches with `_:a`, `_:b…` stands for the same individual on
  both sides, and `_:p…` for matched ones. A folded individual occurs once in its
  line and in no other open line, so each `_:h…` stands for one individual of its
  own. Match those at the same place in the text. Their hashes are equal, and
  smaller, so all that they account for matches too. With equal elements in a set,
  either element may take either place, and the argument is the same.
- **A `+` with a hash.** By fact 3, both were made with equally many fixed
  individuals. The last of them is *x* itself, on both sides, and the others were
  fixed before, so they are matched already. By fact 1 both parts ended in the
  same way. The smaller hash gives the matching.
- **Together.** The strings of one list account for different individuals, and
  they share only *x* and the individuals that are fixed or have canonical labels.
  The matchings agree on those, so together they are one matching.
- **A try.** Its result is the hash of an individual, and so are the hashes of the
  parts that end with rule 2. A part that ends with rule 1 is one text.

> **Extension.** Match a part with itself, or with another part that has the same
> fixed individuals, such that the fixed individuals stay in place and the lines
> match. This, and nothing else moved, is a symmetry of the whole document.

A line that a part accounts for mentions, besides individuals that the part
accounts for, only individuals that are fixed or have canonical labels. They stay
in place. Every other line of the document mentions no individual that the part
accounts for, because such a line would be open for one of them. So those lines do
not change. This holds at any depth, for a part of a part as well.

Every free choice is now covered:

- **Two parts with equal hashes**, whether tied parts of the document or parts
  that hang off one fixed individual. The claim matches them, and exchanging them
  is a symmetry by the extension.
- **Two equal notes or two equal elements in a text.** The same holds for all that
  they account for.
- **Two tries with equal results.** Both account for the whole part, so the claim
  matches the part with itself, and *x* of one try with *x* of the other. The
  individuals that were fixed before stay in place. So this is a symmetry, and it
  takes one order to the other.

In the other direction, canonical labels are distinct, so equal canonical forms
mean equal lines up to a renaming.

Three details carry the argument, and each is easy to miss:

- **Attachment.** A part's hash includes how it is attached, because the fixed
  individuals have tokens of their own in its lines. Take two fixed individuals,
  and two contacts that are each known by one of them. If all fixed individuals
  had one token, the contacts would have equal hashes when they are known by
  different people, although they cannot be exchanged. With `_:p0` and `_:p1` the
  hashes differ.
- **One occurrence.** An individual that occurs twice in its line is not folded.
  Otherwise `DisjointClasses` of the sets {x, y}, {y, z}, {z, x} and of three more
  such sets of u, v, w would have the same text as a ring of six, with the same
  `_:h…` twelve times.
- **Whole lines.** A hash that recorded only which *pairs* of individuals occur
  together, as is enough for an RDF triple, would lose information for
  `DifferentIndividuals` with three members.

### Cost and limits

Everything but rule 5 takes little time.

- **Trees and stars** of any size and depth, and any number of them, are folded
  completely by rule 3, or by the leaves of one member in rule 4. Each line is
  written and hashed twice: once for the views that its individuals have of it,
  and once when it is settled. This also holds for a line that names many
  individuals, since a view adds only the positions of one individual. So for *n*
  bytes of input, about *n* bytes are written and hashed, and *n* log *n* is the
  time for sorting. Sets inside sets are sorted at each level, which multiplies
  this by their depth. A writer needs to look again only at individuals whose
  lines changed.
- **Leaves with several members** need a search for cuts in what is left of the
  part, for each round of rule 4. The time is that search times the number of
  rounds.
- **Tangled individuals** remain for rule 5: every two of them are connected in
  more than one way, or one line holds them in several places. Every candidate
  costs the work for the whole tangle, so a ring of *n* takes a time proportional
  to *n*². So do two axioms that name the same *n* individuals, even when a writer
  notices that all of them can be exchanged. A ring whose links are all sets
  inside one axiom takes *n*³, because fixing one individual does not divide that
  line. When a tangle stays tangled after one individual is fixed, the numbers of
  candidates multiply, up to a factorial. Separate tangles, also those that only
  share an individual, add up and do not multiply.

Such inputs are rare, but an attacker can construct them; RDFC-1.0 [calls them
poison](https://www.w3.org/TR/rdf-canon/#dataset-poisoning).

- A canonical writer MUST limit the work, and SHOULD limit the memory, that it
  spends on tied individuals. It chooses the limits and what they count, and
  SHOULD make them configurable.
- Whether a writer fails with `E23` MUST NOT depend on the labels or the order of
  the input. So it cannot count the bytes of the labels, nor work that depends on
  which candidate happens to come first. A document that one user can hash could
  otherwise fail for another one.
- When a limit is exceeded, it MUST fail with error `E23` and MUST NOT produce
  output. It MUST NOT fall back to another labelling.
- A limit never changes the result: the outcome is the canonical form defined here
  or an error. Two writers with different limits can disagree about whether they
  succeed, but never about the bytes.
- A writer MUST NOT fail with `E23` merely because individuals are tied. The
  number of look-alikes in trees and stars SHOULD be limited only by memory. Tied
  individuals that lines connect must be kept together, so a writer needs memory
  in proportion to one tied part of the document. Everything else can be sorted on
  disk.
- A writer MAY skip work whose outcome is known. If exchanging two candidates is a
  symmetry, for example, one of them is enough.

A document that fails with `E23` is still a valid document. The code says that
this writer did not compute its canonical form.

### Labels

The labels keep the pattern `_:b0`. RDFC-1.0 writes `_:c14n0`. That
pattern is not used here because it would suggest that the labels are those
that RDFC-1.0 gives to the RDF graph of the ontology, and they are not: the
hashed texts and the method differ, so the numbers differ. A label is only
meaningful within its document. A small change to an ontology can renumber
other individuals, as in RDFC-1.0.

### Comparison with RDFC-1.0

[RDF Dataset Canonicalization](https://www.w3.org/TR/rdf-canon/) (RDFC-1.0) solves
the same problem for the blank nodes of RDF. This method takes from it:

- the first-degree hash, in which all others look alike, and labels in the order
  of the unique hashes;
- SHA-256 over sorted lines, so that the result does not depend on the input order;
- the least result among several tries, and a limit on the work.

It differs in what happens to tied individuals:

| | RDFC-1.0 | This method |
| --- | --- | --- |
| Neighbours with the same hash | every order is tried, *k*! for *k* neighbours | hashed separately and sorted |
| Tries | orders of neighbours | single individuals, only within a tangle |
| Why | one walk numbers all neighbours, so their order changes the text | the hash of a part contains no numbers from its neighbouring parts |
| Hashed unit | quads, with the position of at most three blank nodes | whole lines, with any number of individuals |

A person with twelve anonymous contacts that look alike shows the difference. RDFC-1.0
may have to compare 12! orders, about 479 million. Here the twelve hashes are
computed once and sorted.

RDFC-1.0 itself could be used after the
[Mapping to RDF Graphs](https://www.w3.org/TR/owl2-mapping-to-rdf/):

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

The price is that this method has not had the review that RDFC-1.0 had. The
note above is one part of the evidence for it. The other part is the reference
script. `scripts/test_canonical_reference.py` compares its results with an exhaustive
search on small random documents. It also counts the canonical forms of all graphs with up
to five individuals, and of other small families, and finds as many as there are
graphs up to a renaming.

### Test vectors

The directory `examples/canonical/` has a document and its expected canonical
form for each case. They are shown in full on the
[canonical examples](https://legra-ai.github.io/owl-json-codec/docs/canonical-examples/)
page. `scripts/canonical_vectors.py` generates the expected bytes with
`scripts/canonical_reference.py`, which follows this section literally and
shares no code with the Rust crate.

| Document | What it tests |
| --- | --- |
| `neighbours` | two parents that differ only through their children |
| `chain` | two chains that differ only four steps away |
| `contacts` | twelve contacts of one person that are all alike, each with an address |
| `contacts-by-city` | the same, but the cities of the addresses differ |
| `contacts-of-two` | two tied people with twelve contacts each, who know one more person each |
| `cycle-of-six`, `two-cycles-of-three` | the same first-degree hashes, but different ontologies |
| `rings-and-trees` | two rings and a tree that one axiom connects |
| `twins` | individuals that nothing tells apart |
| `sets` | three individuals in one set, individuals in nested expressions, and one individual twice |
| `sets-of-sets` | equal sets inside a set, which only the positions of an individual tell apart |
| `annotations` | individuals in nested annotations and in the header |
| `graphs` | individuals that differ only through the graph of an axiom |
| `petersen` | ten individuals in a symmetric network, where several must be tried |
| `plain-literals` | what is a language tag in an `rdf:PlainLiteral` and what is not |
| `poison` | a tangle with 10! symmetries: a writer gives the canonical form or `E23`, and nothing else |

Four more documents are too long to show. A writer MUST be able to handle them. They
have the header `{"owlJson":"1","prefixes":{"":"http://example.org/family#"}}`.

- `contacts` and `contacts-by-city` with 1,000 contacts instead of twelve: contact
  `_:c`*i* has the address `_:a`*i*, for *i* from 0 to 999, in the city `City 0`, or
  in `City` followed by the remainder of *i* divided by 3.
- One `DifferentIndividuals` axiom with 8,000 individuals, `_:m0` to `_:m7999`. In the
  second document, each also has the axiom
  `{"DataPropertyAssertion":[":number","_:m`*i*`",{"Literal":["`*i*`"]}]}`, so that
  none are tied.

The SHA-256 hashes of their canonical forms are:

| Document | SHA-256 of the canonical form |
| --- | --- |
| 1,000 contacts in one city | `7e617d80cade31460bdb128a6e48243c12124c21c8ee394fc9be2e4918ad8b02` |
| 1,000 contacts in three cities | `0602deca3f5e17a2a03ce23edd70374de7d92e532a53ea31778cc5b714398542` |
| 8,000 individuals in one axiom | `a25009b29b4dd92dc3e145ace6ea711352dc34cfaf46540bf2ca67697ed7078b` |
| 8,000 individuals in one axiom, each with a number | `61d1bf903485fe8f4b168f15750a2f4f4cf21a26e43542ec697edbb110d4b73b` |
