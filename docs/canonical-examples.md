---
title: Canonical examples
nav_order: 3
---

# Canonical examples

Each document is followed by its canonical form, byte for byte. Most of them are test
vectors for the labels of anonymous individuals; the
[specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/) defines the
method in its section *Canonical form*. The files are in `examples/canonical/`, and
`scripts/canonical_reference.py` generates the canonical forms.

## neighbours

Two parents that differ only through the names of their children.

    {% include-markdown "examples/canonical/neighbours.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/neighbours.canonical.owjl" %}

## chain

Two chains that differ only in the name at their end, four steps away from their start.

    {% include-markdown "examples/canonical/chain.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/chain.canonical.owjl" %}

## contacts

Twelve contacts of one person. All are alike, each with an address in the same city.

    {% include-markdown "examples/canonical/contacts.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/contacts.canonical.owjl" %}

## contacts-by-city

The same twelve contacts, but the cities of their addresses differ.

    {% include-markdown "examples/canonical/contacts-by-city.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/contacts-by-city.canonical.owjl" %}

## contacts-of-two

Two people who each know twelve others, each of whom knows one more. No orders need to be tried.

    {% include-markdown "examples/canonical/contacts-of-two.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/contacts-of-two.canonical.owjl" %}

## cycle-of-six

Six people who know each other in one cycle. Every one of them has the same first-degree hash.

    {% include-markdown "examples/canonical/cycle-of-six.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/cycle-of-six.canonical.owjl" %}

## two-cycles-of-three

Two cycles of three. The first-degree hashes equal those of the cycle of six, but the ontology is another one.

    {% include-markdown "examples/canonical/two-cycles-of-three.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/two-cycles-of-three.canonical.owjl" %}

## rings-and-trees

A ring of three, a ring of six and a tree, which one axiom with six individuals connects. Parts hang off a tangle, and a tangle remains after one individual is fixed.

    {% include-markdown "examples/canonical/rings-and-trees.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/rings-and-trees.canonical.owjl" %}

## twins

Two people of whom nothing else is known, and two names for one individual. Either choice gives the same bytes.

    {% include-markdown "examples/canonical/twins.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/twins.canonical.owjl" %}

## sets

Axioms with three individuals, individuals in a nested expression, and an axiom that names one individual twice.

    {% include-markdown "examples/canonical/sets.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/sets.canonical.owjl" %}

## sets-of-sets

Sets inside sets that look alike as long as nobody has a label. Only who occurs in which of them tells the individuals apart.

    {% include-markdown "examples/canonical/sets-of-sets.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/sets-of-sets.canonical.owjl" %}

## annotations

Individuals in nested annotations and in the annotations of the header.

    {% include-markdown "examples/canonical/annotations.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/annotations.canonical.owjl" %}

## graphs

Two pairs of people that differ only through the graph of one axiom.

    {% include-markdown "examples/canonical/graphs.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/graphs.canonical.owjl" %}

## petersen

Ten individuals that differ in pairs as the edges of the Petersen graph. All of them are alike, and several must be tried.

    {% include-markdown "examples/canonical/petersen.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/petersen.canonical.owjl" %}

## plain-literals

Values of `rdf:PlainLiteral` with and without a language tag. What follows the last `@` is often no language tag, as in an email address, and then all of it is plain text.

    {% include-markdown "examples/canonical/plain-literals.owjl" %}

Canonical form:

    {% include-markdown "examples/canonical/plain-literals.canonical.owjl" %}

## poison

Ten individuals who each know nine of ten others, all but their own counterpart. Fixing one of them leaves the others tangled, so the numbers of candidates multiply. A writer gives the canonical form or error `E23`, so no expected bytes are given.

    {% include-markdown "examples/canonical/poison.owjl" %}
