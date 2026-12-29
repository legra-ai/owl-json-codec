---
title: Invalid examples
nav_order: 2
---

# Invalid examples

A reader must reject each of these documents. All are line documents. The file name starts with the
expected error code; the [specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/) defines the codes
in its section *Errors*. The files are in `examples/invalid/`, and each one is
shown in full, included when the site is built. Valid documents are on the
[examples](examples.md) page.

| File | Error |
| --- | --- |
| [`E01-missing-header.owjl`](#e01-missing-headerowjl) | `E01` |
| [`E03-version.owjl`](#e03-versionowjl) | `E03` |
| [`E05-annotations-on-expression.owjl`](#e05-annotations-on-expressionowjl) | `E05` |
| [`E05-old-header-names.owjl`](#e05-old-header-namesowjl) | `E05` |
| [`E05-old-type-header.owjl`](#e05-old-type-headerowjl) | `E05` |
| [`E05-unknown-member.owjl`](#e05-unknown-memberowjl) | `E05` |
| [`E06-entity-object-in-expression.owjl`](#e06-entity-object-in-expressionowjl) | `E06` |
| [`E06-old-literal-object.owjl`](#e06-old-literal-objectowjl) | `E06` |
| [`E06-old-type-axiom.owjl`](#e06-old-type-axiomowjl) | `E06` |
| [`E06-unknown-construct.owjl`](#e06-unknown-constructowjl) | `E06` |
| [`E07-late-construct-key.owjl`](#e07-late-construct-keyowjl) | `E07` |
| [`E07-missing-construct-key.owjl`](#e07-missing-construct-keyowjl) | `E07` |
| [`E08-array-for-single-argument.owjl`](#e08-array-for-single-argumentowjl) | `E08` |
| [`E08-empty-key.owjl`](#e08-empty-keyowjl) | `E08` |
| [`E08-empty-literal.owjl`](#e08-empty-literalowjl) | `E08` |
| [`E08-literal-not-an-array.owjl`](#e08-literal-not-an-arrayowjl) | `E08` |
| [`E08-too-few-arguments.owjl`](#e08-too-few-argumentsowjl) | `E08` |
| [`E08-too-many-arguments.owjl`](#e08-too-many-argumentsowjl) | `E08` |
| [`E08-unpaired-facet.owjl`](#e08-unpaired-facetowjl) | `E08` |
| [`E10-datatype-not-an-iri.owjl`](#e10-datatype-not-an-iriowjl) | `E10` |
| [`E10-location-as-import-iri.owjl`](#e10-location-as-import-iriowjl) | `E10` |
| [`E12-bad-direction.owjl`](#e12-bad-directionowjl) | `E12` |
| [`E12-direction-after-datatype.owjl`](#e12-direction-after-datatypeowjl) | `E12` |
| [`E12-direction-without-language.owjl`](#e12-direction-without-languageowjl) | `E12` |
| [`E12-empty-language-tag.owjl`](#e12-empty-language-tagowjl) | `E12` |
| [`E12-lang-string-without-language.owjl`](#e12-lang-string-without-languageowjl) | `E12` |
| [`E13-numeric-cardinality.owjl`](#e13-numeric-cardinalityowjl) | `E13` |
| [`E15-carriage-return-between-axioms.owjl`](#e15-carriage-return-between-axiomsowjl) | `E15` |
| [`E18-second-construct-key.owjl`](#e18-second-construct-keyowjl) | `E18` |
| [`E20-undeclared-graph.owjl`](#e20-undeclared-graphowjl) | `E20` |
| [`E25-data-range-arity.owjl`](#e25-data-range-arityowjl) | `E25` |
| [`E26-empty-import-entry.owjl`](#e26-empty-import-entryowjl) | `E26` |
| [`E26-import-without-location.owjl`](#e26-import-without-locationowjl) | `E26` |
| [`E26-location-in-angle-brackets.owjl`](#e26-location-in-angle-bracketsowjl) | `E26` |
| [`E26-location-not-a-string.owjl`](#e26-location-not-a-stringowjl) | `E26` |

## E01-missing-header.owjl

Expected error: `E01`.

    {% include-markdown "examples/invalid/E01-missing-header.owjl" %}

## E03-version.owjl

Expected error: `E03`.

    {% include-markdown "examples/invalid/E03-version.owjl" %}

## E05-annotations-on-expression.owjl

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-annotations-on-expression.owjl" %}

## E05-old-header-names.owjl

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-old-header-names.owjl" %}

## E05-old-type-header.owjl

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-old-type-header.owjl" %}

## E05-unknown-member.owjl

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-unknown-member.owjl" %}

## E06-entity-object-in-expression.owjl

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-entity-object-in-expression.owjl" %}

## E06-old-literal-object.owjl

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-old-literal-object.owjl" %}

## E06-old-type-axiom.owjl

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-old-type-axiom.owjl" %}

## E06-unknown-construct.owjl

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-unknown-construct.owjl" %}

## E07-late-construct-key.owjl

Expected error: `E07`.

    {% include-markdown "examples/invalid/E07-late-construct-key.owjl" %}

## E07-missing-construct-key.owjl

Expected error: `E07`.

    {% include-markdown "examples/invalid/E07-missing-construct-key.owjl" %}

## E08-array-for-single-argument.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-array-for-single-argument.owjl" %}

## E08-empty-key.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-empty-key.owjl" %}

## E08-empty-literal.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-empty-literal.owjl" %}

## E08-literal-not-an-array.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-literal-not-an-array.owjl" %}

## E08-too-few-arguments.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-too-few-arguments.owjl" %}

## E08-too-many-arguments.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-too-many-arguments.owjl" %}

## E08-unpaired-facet.owjl

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-unpaired-facet.owjl" %}

## E10-datatype-not-an-iri.owjl

Expected error: `E10`.

    {% include-markdown "examples/invalid/E10-datatype-not-an-iri.owjl" %}

## E10-location-as-import-iri.owjl

Expected error: `E10`.

    {% include-markdown "examples/invalid/E10-location-as-import-iri.owjl" %}

## E12-bad-direction.owjl

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-bad-direction.owjl" %}

## E12-direction-after-datatype.owjl

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-direction-after-datatype.owjl" %}

## E12-direction-without-language.owjl

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-direction-without-language.owjl" %}

## E12-empty-language-tag.owjl

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-empty-language-tag.owjl" %}

## E12-lang-string-without-language.owjl

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-lang-string-without-language.owjl" %}

## E13-numeric-cardinality.owjl

Expected error: `E13`.

    {% include-markdown "examples/invalid/E13-numeric-cardinality.owjl" %}

## E15-carriage-return-between-axioms.owjl

Expected error: `E15`.

A carriage return alone does not end a line, so the second line has two axioms:

    {% include-markdown "examples/invalid/E15-carriage-return-between-axioms.owjl" %}

## E18-second-construct-key.owjl

Expected error: `E18`.

    {% include-markdown "examples/invalid/E18-second-construct-key.owjl" %}

## E20-undeclared-graph.owjl

Expected error: `E20`.

    {% include-markdown "examples/invalid/E20-undeclared-graph.owjl" %}

## E25-data-range-arity.owjl

Expected error: `E25`.

    {% include-markdown "examples/invalid/E25-data-range-arity.owjl" %}

## E26-empty-import-entry.owjl

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-empty-import-entry.owjl" %}

## E26-import-without-location.owjl

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-import-without-location.owjl" %}

## E26-location-in-angle-brackets.owjl

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-location-in-angle-brackets.owjl" %}

## E26-location-not-a-string.owjl

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-location-not-a-string.owjl" %}
