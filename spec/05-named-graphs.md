# Named-graph extension

## Purpose

OWL 2 maps an ontology to and from a single RDF graph. Legra's
**legra-owl-3** design (OWL over named graphs, in the Legra design document
`legra-owl-3-named-graphs`) keeps the graph of every axiom and lets the user
say which graphs are reasoned over together. Under that design, a graph tag
on an axiom records provenance. A *context*, which is the union of an
explicit set of graphs, is the unit of truth, and within one context the
plain OWL 2 semantics apply. The union of all graphs gives exactly the OWL 2
result.

OWL/JSON reserves one member for this, so that a multi-graph ontology can be
carried in one OWL/JSON stream. This specification defines only the syntax
of the member and how readers must treat it. Its meaning belongs to
legra-owl-3. Plain OWL 2 processing is unaffected.

## Syntax

- The header declares the extension: `"extensions": ["graph"]`.
- Any axiom object MAY then carry a `graph` member whose value is an IRI
  reference naming the graph that holds the axiom.
- An axiom without `graph` belongs to the **default graph**.
- `graph` occurs only on axiom objects: not on the header, not on
  annotations, and not on expressions.
- A `graph` member in a document whose header does not declare the
  extension is an error (`E20`), whatever kind of reader reads it.

Declaring the extension in the header lets a reader fail on line 1,
before it has consumed any axioms. A document that declares the extension
but contains no `graph` member is valid. It reads exactly like the same
document without the declaration.

```json
{"owlJson":"1","type":"Ontology","extensions":["graph"],"prefixes":{"":"http://example.org/people#"},"ontologyIRI":"<http://example.org/people>"}
{"type":"SubClassOf","subClassExpression":":Woman","superClassExpression":":Person","graph":"<urn:g:schema>"}
{"type":"ClassAssertion","classExpression":":Woman","individual":":Mary","graph":"<urn:g:data>"}
{"type":"ClassAssertion","classExpression":":Person","individual":":Mary"}
```

## Reader behaviour

**OWL 2 readers (default).** A reader that is not graph-aware MUST reject a
document whose header declares the `graph` extension. It does so on the
header line, with error `E21`. This is the default.

**Explicit flattening (opt-in).** An OWL 2 reader MAY offer an explicit
option, such as a `flatten_graphs` read option or a `--flatten-graphs`
command-line flag. With it, the reader accepts the extension, drops every
`graph` member, and loads the union of all graphs as one ontology. A reader
that flattens MUST report a typed notice (`N01`, "named graphs flattened")
that states it did so. The notice also reports the number of distinct graphs
that were merged. Flattening is never the default, and it never happens
without the notice.

**Graph-aware readers** (legra-owl-3) preserve the member, and tag each axiom
they report with its graph IRI, or with the default graph when it has none.

**Writers.** A writer emits `graph` only when it also declares the extension
in the header. A writer converting to Functional-Style Syntax or OWL/XML
cannot represent graphs. It MUST fail with error `E22` unless the caller has
explicitly asked for flattening, in which case the same notice `N01` applies.

## Why reject by default

The two candidate defaults were to reject the document, or to ignore the
member with a warning. Rejecting was chosen:

- **Ignoring changes meaning silently.** Under legra-owl-3, an axiom in graph
  G holds only in the contexts that include G. Reading every axiom into one
  ontology yields the union context. That is a legitimate result, but it is
  a different ontology from any single context, and it may be inconsistent
  where each context is consistent. A warning that a pipeline does not
  surface still produces that ontology.
- **Lossless means lossless.** The format promises exact round trips. A
  reader that drops a member breaks that promise without saying so.
- **Failing on line 1 is cheap.** The header declaration means a reader
  rejects the document before it has read or processed any axioms.
- **Flattening is still available**, but as an explicit decision by the
  caller, which the notice then makes visible in the output.
