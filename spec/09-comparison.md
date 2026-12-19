| | Functional-Style Syntax | OWL/XML | JSON-LD of the RDF mapping | obographs | **OWL/JSON** |
| --- | --- | --- | --- | --- | --- |
| Follows the structural specification | yes, by definition | yes, element per construct | no: follows the RDF mapping | no: graph-oriented | yes, object per construct |
| Covers all of OWL 2 | yes | yes | yes | no, a subset | yes |
| Arguments | positional | positional (child element order) | RDF triples | named | positional, tagged by construct name |
| Axiom annotations | inline | inline | reified (`owl:Axiom`, `owl:annotatedSource/Property/Target`) | partly (`meta`) | inline (`annotations`) |
| One axiom per unit, streamable | no: one nested `Ontology( … )` | no: one XML tree | no: blank-node lists span many nodes | no | yes: one per line |
| Generic tooling | OWL tools only | XML tools | JSON-LD/RDF tools | JSON tools | JSON tools |

**Functional-Style Syntax** is the structural specification's own notation,
and OWL/JSON mirrors it one to one. Arguments have the same order in both.
The differences are objects and arrays instead of parenthesized terms,
annotations behind the arguments instead of before them, declarations without
the word `Declaration`, one axiom per line instead of a single `Ontology( … )` term, and the prefix table in the
header line. A FS → OWL/JSON → FS round trip preserves the structure. It
does not preserve layout, comments or the order of prefix declarations,
which FS does not give meaning to either.

**OWL/XML** made the same choice in XML, as Michael Schneider pointed out in
2016: it modelled the XML syntax on the Functional Syntax. OWL/XML relies on
child order for arguments, for example the two class expressions of
`SubClassOf`, and so does OWL/JSON. Everything OWL/XML can express,
OWL/JSON can express, and the reverse holds except for the RDF 1.2 literal
direction and the named-graph extension (error `E22`).

**JSON-LD of the RDF mapping** is a complete serialization of OWL 2, but of
its RDF graph, not of its structure. Class expressions become blank-node
structures with `rdf:first`/`rdf:rest` lists. Axiom annotations become
reified `owl:Axiom` nodes that repeat the annotated triple. An n-ary axiom
such as `DisjointClasses` with three operands becomes an
`owl:AllDisjointClasses` node with a list. Rebuilding the axioms requires
the reverse mapping of the
[Mapping to RDF Graphs](https://www.w3.org/TR/owl2-mapping-to-rdf/), §3, over
the whole graph, because the triples of one axiom may be anywhere in the
document. Chris Mungall observed in 2016 that a JSON-LD context "exposes too
much of the RDF mapping of OWL". [JSON-LD 1.1](https://www.w3.org/TR/json-ld11/)
remains the right choice when the RDF graph itself is the subject.

**obographs** ([geneontology/obographs](https://github.com/geneontology/obographs))
is a JSON and YAML model of ontologies as graphs of nodes and edges, with
logical definitions and a set of axiom patterns. It was designed for the
OBO bioinformatics community. In Mungall's 2016 description it is
"semantically equivalent or a subset of OWL" and "does not structurally
mirror either RDF graphs or functional syntax". Arbitrary nested class
expressions, for example, have no general representation in its published model. It is a good format
for browsing and graph tools, but it is not a lossless serialization of OWL 2.
