---
title: Invalid examples
nav_order: 2
---

# Invalid examples

A reader must reject each of these documents. The file name starts with the
expected error code; the [specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/) defines the codes
in its section *Errors*. The files are in `examples/invalid/`, and each one is
shown in full, included when the site is built. Valid documents are on the
[examples](examples.md) page.

| File | Error |
| --- | --- |
| [`E01-missing-header.owj`](#e01-missing-headerowj) | `E01` |
| [`E03-version.owj`](#e03-versionowj) | `E03` |
| [`E05-annotations-on-expression.owj`](#e05-annotations-on-expressionowj) | `E05` |
| [`E05-old-header-names.owj`](#e05-old-header-namesowj) | `E05` |
| [`E05-old-type-header.owj`](#e05-old-type-headerowj) | `E05` |
| [`E05-unknown-member.owj`](#e05-unknown-memberowj) | `E05` |
| [`E06-entity-object-in-expression.owj`](#e06-entity-object-in-expressionowj) | `E06` |
| [`E06-old-literal-object.owj`](#e06-old-literal-objectowj) | `E06` |
| [`E06-old-type-axiom.owj`](#e06-old-type-axiomowj) | `E06` |
| [`E06-unknown-construct.owj`](#e06-unknown-constructowj) | `E06` |
| [`E07-late-construct-key.owj`](#e07-late-construct-keyowj) | `E07` |
| [`E07-missing-construct-key.owj`](#e07-missing-construct-keyowj) | `E07` |
| [`E08-array-for-single-argument.owj`](#e08-array-for-single-argumentowj) | `E08` |
| [`E08-empty-key.owj`](#e08-empty-keyowj) | `E08` |
| [`E08-empty-literal.owj`](#e08-empty-literalowj) | `E08` |
| [`E08-literal-not-an-array.owj`](#e08-literal-not-an-arrayowj) | `E08` |
| [`E08-too-few-arguments.owj`](#e08-too-few-argumentsowj) | `E08` |
| [`E08-too-many-arguments.owj`](#e08-too-many-argumentsowj) | `E08` |
| [`E08-unpaired-facet.owj`](#e08-unpaired-facetowj) | `E08` |
| [`E10-datatype-not-an-iri.owj`](#e10-datatype-not-an-iriowj) | `E10` |
| [`E10-location-as-import-iri.owj`](#e10-location-as-import-iriowj) | `E10` |
| [`E12-bad-direction.owj`](#e12-bad-directionowj) | `E12` |
| [`E12-direction-after-datatype.owj`](#e12-direction-after-datatypeowj) | `E12` |
| [`E12-direction-without-language.owj`](#e12-direction-without-languageowj) | `E12` |
| [`E12-empty-language-tag.owj`](#e12-empty-language-tagowj) | `E12` |
| [`E12-lang-string-without-language.owj`](#e12-lang-string-without-languageowj) | `E12` |
| [`E13-numeric-cardinality.owj`](#e13-numeric-cardinalityowj) | `E13` |
| [`E18-second-construct-key.owj`](#e18-second-construct-keyowj) | `E18` |
| [`E20-undeclared-graph.owj`](#e20-undeclared-graphowj) | `E20` |
| [`E25-data-range-arity.owj`](#e25-data-range-arityowj) | `E25` |
| [`E26-empty-import-entry.owj`](#e26-empty-import-entryowj) | `E26` |
| [`E26-import-without-location.owj`](#e26-import-without-locationowj) | `E26` |
| [`E26-location-in-angle-brackets.owj`](#e26-location-in-angle-bracketsowj) | `E26` |
| [`E26-location-not-a-string.owj`](#e26-location-not-a-stringowj) | `E26` |

## E01-missing-header.owj

Expected error: `E01`.

    {% include-markdown "examples/invalid/E01-missing-header.owj" %}

## E03-version.owj

Expected error: `E03`.

    {% include-markdown "examples/invalid/E03-version.owj" %}

## E05-annotations-on-expression.owj

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-annotations-on-expression.owj" %}

## E05-old-header-names.owj

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-old-header-names.owj" %}

## E05-old-type-header.owj

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-old-type-header.owj" %}

## E05-unknown-member.owj

Expected error: `E05`.

    {% include-markdown "examples/invalid/E05-unknown-member.owj" %}

## E06-entity-object-in-expression.owj

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-entity-object-in-expression.owj" %}

## E06-old-literal-object.owj

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-old-literal-object.owj" %}

## E06-old-type-axiom.owj

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-old-type-axiom.owj" %}

## E06-unknown-construct.owj

Expected error: `E06`.

    {% include-markdown "examples/invalid/E06-unknown-construct.owj" %}

## E07-late-construct-key.owj

Expected error: `E07`.

    {% include-markdown "examples/invalid/E07-late-construct-key.owj" %}

## E07-missing-construct-key.owj

Expected error: `E07`.

    {% include-markdown "examples/invalid/E07-missing-construct-key.owj" %}

## E08-array-for-single-argument.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-array-for-single-argument.owj" %}

## E08-empty-key.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-empty-key.owj" %}

## E08-empty-literal.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-empty-literal.owj" %}

## E08-literal-not-an-array.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-literal-not-an-array.owj" %}

## E08-too-few-arguments.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-too-few-arguments.owj" %}

## E08-too-many-arguments.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-too-many-arguments.owj" %}

## E08-unpaired-facet.owj

Expected error: `E08`.

    {% include-markdown "examples/invalid/E08-unpaired-facet.owj" %}

## E10-datatype-not-an-iri.owj

Expected error: `E10`.

    {% include-markdown "examples/invalid/E10-datatype-not-an-iri.owj" %}

## E10-location-as-import-iri.owj

Expected error: `E10`.

    {% include-markdown "examples/invalid/E10-location-as-import-iri.owj" %}

## E12-bad-direction.owj

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-bad-direction.owj" %}

## E12-direction-after-datatype.owj

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-direction-after-datatype.owj" %}

## E12-direction-without-language.owj

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-direction-without-language.owj" %}

## E12-empty-language-tag.owj

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-empty-language-tag.owj" %}

## E12-lang-string-without-language.owj

Expected error: `E12`.

    {% include-markdown "examples/invalid/E12-lang-string-without-language.owj" %}

## E13-numeric-cardinality.owj

Expected error: `E13`.

    {% include-markdown "examples/invalid/E13-numeric-cardinality.owj" %}

## E18-second-construct-key.owj

Expected error: `E18`.

    {% include-markdown "examples/invalid/E18-second-construct-key.owj" %}

## E20-undeclared-graph.owj

Expected error: `E20`.

    {% include-markdown "examples/invalid/E20-undeclared-graph.owj" %}

## E25-data-range-arity.owj

Expected error: `E25`.

    {% include-markdown "examples/invalid/E25-data-range-arity.owj" %}

## E26-empty-import-entry.owj

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-empty-import-entry.owj" %}

## E26-import-without-location.owj

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-import-without-location.owj" %}

## E26-location-in-angle-brackets.owj

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-location-in-angle-brackets.owj" %}

## E26-location-not-a-string.owj

Expected error: `E26`.

    {% include-markdown "examples/invalid/E26-location-not-a-string.owj" %}
