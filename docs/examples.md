---
title: Examples
nav_order: 1
---

# Examples

These are the valid OWL/JSON documents of the repository, shown in full. Line
documents have the extension `.owjl`, pretty documents `.owj`. Each
one is the file itself, included when the site is built. The
[specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/) explains them in its appendix
*Worked examples*. Documents that a reader must reject are on the
[invalid examples](invalid-examples.md) page.

## The OWL 2 Primer ontology

The complete sample ontology of the
[OWL 2 Primer (Second Edition), section 13](https://www.w3.org/TR/2012/REC-owl2-primer-20121211/#Appendix:_The_Complete_Sample_Ontology):
one header line and 111 axiom lines. It is derived from the Primer,
© 2012 W3C (MIT, ERCIM, Keio), under the
[W3C document license](https://www.w3.org/copyright/document-license-2023/).

The Primer imports an IRI that ends in `.owl`. That IRI is the W3C's own. The
media type decides the syntax of the imported document; the suffix is only a
last resort.

### Line form

`examples/primer.owjl`, one axiom per line:

    {% include-markdown "examples/primer.owjl" %}

### Pretty form

`examples/primer.owj`, the same ontology as a single JSON document:

    {% include-markdown "examples/primer.owj" %}

## Tricky cases

`examples/tricky-annotations-anonymous.owjl` covers a version IRI, two imports,
ontology annotations, anonymous individuals, annotations nested three deep, a
right-to-left literal, a cardinality beyond 2^64, binary data ranges, facets,
escaped characters and `HasKey` with an empty group:

    {% include-markdown "examples/tricky-annotations-anonymous.owjl" %}

## Import locations

`examples/import-locations.owjl` has one import with a relative, an `s3:` and
an `https:` location, and one import with only its IRI:

    {% include-markdown "examples/import-locations.owjl" %}

## Windows line ends

`examples/windows-line-ends.owjl` and `examples/windows-line-ends.owj` hold the
same ontology. Every line ends with a carriage return and a line feed, as Git
writes text files on Windows. A reader accepts that in both forms:

    {% include-markdown "examples/windows-line-ends.owjl" %}

    {% include-markdown "examples/windows-line-ends.owj" %}

## Named graphs

`examples/graph-extension.owjl` declares the named-graph extension in its
header and assigns axioms to graphs:

    {% include-markdown "examples/graph-extension.owjl" %}
