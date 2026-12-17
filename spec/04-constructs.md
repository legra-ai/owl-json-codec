# Constructs

## Rules

Every construct of the structural specification that is not an entity, an
anonymous individual or an IRI is one JSON object:

- `type` is the name of the construct's structural class, spelled exactly
  as in the structural specification and in Functional-Style Syntax.
- Every other member is named after an association of that class in the
  structural specification's UML diagrams, in lower camel case:
  `subClassExpression`, `classExpressions`, `objectPropertyExpression`,
  `sourceIndividual`, `axiomAnnotations`. A member whose value is a set or a
  list has a plural name and an array value.
- No other members are allowed (error `E05`), and every required member must
  be present (error `E07`).
- Arrays preserve order and repetition as written. Associations that the
  structural specification defines as sets are still written as arrays, in
  document order. Only the [canonical form](#canonical-form) sorts them.
- `null`, `true`, `false` and JSON numbers do not occur anywhere in a
  document (error `E09`).

Every axiom object MAY carry `axiomAnnotations` (see [Annotations](#annotations)),
and, with the named-graph extension, `graph`. These two members are left out
of the tables below.

The member names in the tables are this specification's rendering of the
structural association names. They are normative. The JSON Schema in
[JSON Schema](#json-schema) is generated from the same table.

### Unqualified cardinalities

In the structural specification, `ObjectMinCardinality( n P )` abbreviates
`ObjectMinCardinality( n P owl:Thing )`, and the data cardinalities likewise
abbreviate `rdfs:Literal`. In OWL/JSON the optional `classExpression` or
`dataRange` member works the same way: when it is absent, the filler is
`owl:Thing` or `rdfs:Literal`. Writing the filler explicitly is also allowed;
the canonical form leaves it out.

### Sub-property chains

`subObjectPropertyExpression` of `SubObjectPropertyOf` is either an object
property expression or an `ObjectPropertyChain` object:

```json
{"type":"ObjectPropertyChain","objectPropertyExpressions":[":hasParent",":hasParent"]}
```

### Facet restrictions

`DatatypeRestriction.restrictions` holds `FacetRestriction` objects with
`constrainingFacet` (an IRI reference) and `restrictionValue` (a literal).

## Axioms

| `type` | Members |
| --- | --- |
| `Declaration` | `entity`: Entity |
| `SubClassOf` | `subClassExpression`: ClassExpression; `superClassExpression`: ClassExpression |
| `EquivalentClasses` | `classExpressions`: array of ClassExpression, at least 2 |
| `DisjointClasses` | `classExpressions`: array of ClassExpression, at least 2 |
| `DisjointUnion` | `class`: Class; `disjointClassExpressions`: array of ClassExpression, at least 2 |
| `SubObjectPropertyOf` | `subObjectPropertyExpression`: ObjectPropertyExpression or ObjectPropertyChain; `superObjectPropertyExpression`: ObjectPropertyExpression |
| `EquivalentObjectProperties` | `objectPropertyExpressions`: array of ObjectPropertyExpression, at least 2 |
| `DisjointObjectProperties` | `objectPropertyExpressions`: array of ObjectPropertyExpression, at least 2 |
| `InverseObjectProperties` | `objectPropertyExpression1`: ObjectPropertyExpression; `objectPropertyExpression2`: ObjectPropertyExpression |
| `ObjectPropertyDomain` | `objectPropertyExpression`: ObjectPropertyExpression; `domain`: ClassExpression |
| `ObjectPropertyRange` | `objectPropertyExpression`: ObjectPropertyExpression; `range`: ClassExpression |
| `FunctionalObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `InverseFunctionalObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `ReflexiveObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `IrreflexiveObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `SymmetricObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `AsymmetricObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `TransitiveObjectProperty` | `objectPropertyExpression`: ObjectPropertyExpression |
| `SubDataPropertyOf` | `subDataPropertyExpression`: DataProperty; `superDataPropertyExpression`: DataProperty |
| `EquivalentDataProperties` | `dataPropertyExpressions`: array of DataProperty, at least 2 |
| `DisjointDataProperties` | `dataPropertyExpressions`: array of DataProperty, at least 2 |
| `DataPropertyDomain` | `dataPropertyExpression`: DataProperty; `domain`: ClassExpression |
| `DataPropertyRange` | `dataPropertyExpression`: DataProperty; `range`: DataRange |
| `FunctionalDataProperty` | `dataPropertyExpression`: DataProperty |
| `DatatypeDefinition` | `datatype`: Datatype; `dataRange`: DataRange |
| `HasKey` | `classExpression`: ClassExpression; `objectPropertyExpressions`: array of ObjectPropertyExpression; `dataPropertyExpressions`: array of DataProperty |
| `SameIndividual` | `individuals`: array of Individual, at least 2 |
| `DifferentIndividuals` | `individuals`: array of Individual, at least 2 |
| `ClassAssertion` | `classExpression`: ClassExpression; `individual`: Individual |
| `ObjectPropertyAssertion` | `objectPropertyExpression`: ObjectPropertyExpression; `sourceIndividual`: Individual; `targetIndividual`: Individual |
| `NegativeObjectPropertyAssertion` | `objectPropertyExpression`: ObjectPropertyExpression; `sourceIndividual`: Individual; `targetIndividual`: Individual |
| `DataPropertyAssertion` | `dataPropertyExpression`: DataProperty; `sourceIndividual`: Individual; `targetValue`: Literal |
| `NegativeDataPropertyAssertion` | `dataPropertyExpression`: DataProperty; `sourceIndividual`: Individual; `targetValue`: Literal |
| `AnnotationAssertion` | `annotationProperty`: AnnotationProperty; `annotationSubject`: AnnotationSubject; `annotationValue`: AnnotationValue |
| `SubAnnotationPropertyOf` | `subAnnotationProperty`: AnnotationProperty; `superAnnotationProperty`: AnnotationProperty |
| `AnnotationPropertyDomain` | `annotationProperty`: AnnotationProperty; `domain`: IRI |
| `AnnotationPropertyRange` | `annotationProperty`: AnnotationProperty; `range`: IRI |

## Class expressions

| `type` | Members |
| --- | --- |
| `ObjectIntersectionOf` | `classExpressions`: array of ClassExpression, at least 2 |
| `ObjectUnionOf` | `classExpressions`: array of ClassExpression, at least 2 |
| `ObjectComplementOf` | `classExpression`: ClassExpression |
| `ObjectOneOf` | `individuals`: array of Individual, at least 1 |
| `ObjectSomeValuesFrom` | `objectPropertyExpression`: ObjectPropertyExpression; `classExpression`: ClassExpression |
| `ObjectAllValuesFrom` | `objectPropertyExpression`: ObjectPropertyExpression; `classExpression`: ClassExpression |
| `ObjectHasValue` | `objectPropertyExpression`: ObjectPropertyExpression; `individual`: Individual |
| `ObjectHasSelf` | `objectPropertyExpression`: ObjectPropertyExpression |
| `ObjectMinCardinality` | `cardinality`: cardinality; `objectPropertyExpression`: ObjectPropertyExpression; `classExpression`: ClassExpression, optional |
| `ObjectMaxCardinality` | `cardinality`: cardinality; `objectPropertyExpression`: ObjectPropertyExpression; `classExpression`: ClassExpression, optional |
| `ObjectExactCardinality` | `cardinality`: cardinality; `objectPropertyExpression`: ObjectPropertyExpression; `classExpression`: ClassExpression, optional |
| `DataSomeValuesFrom` | `dataPropertyExpressions`: array of DataProperty, at least 1; `dataRange`: DataRange |
| `DataAllValuesFrom` | `dataPropertyExpressions`: array of DataProperty, at least 1; `dataRange`: DataRange |
| `DataHasValue` | `dataPropertyExpression`: DataProperty; `literal`: Literal |
| `DataMinCardinality` | `cardinality`: cardinality; `dataPropertyExpression`: DataProperty; `dataRange`: DataRange, optional |
| `DataMaxCardinality` | `cardinality`: cardinality; `dataPropertyExpression`: DataProperty; `dataRange`: DataRange, optional |
| `DataExactCardinality` | `cardinality`: cardinality; `dataPropertyExpression`: DataProperty; `dataRange`: DataRange, optional |

## Data ranges

| `type` | Members |
| --- | --- |
| `DataIntersectionOf` | `dataRanges`: array of DataRange, at least 2 |
| `DataUnionOf` | `dataRanges`: array of DataRange, at least 2 |
| `DataComplementOf` | `dataRange`: DataRange |
| `DataOneOf` | `literals`: array of Literal, at least 1 |
| `DatatypeRestriction` | `datatype`: Datatype; `restrictions`: array of FacetRestriction, at least 1 |

## Annotations

An annotation is an object:

| Member | Value | Required |
| --- | --- | --- |
| `type` | `"Annotation"` | yes |
| `annotationProperty` | IRI reference | yes |
| `annotationValue` | IRI reference, anonymous individual or literal | yes |
| `annotationAnnotations` | non-empty array of `Annotation` | no |

Annotations nest to any depth through `annotationAnnotations`. They appear in
three places, each a non-empty array that is absent when empty:

- `ontologyAnnotations` in the header;
- `axiomAnnotations` on any axiom;
- `annotationAnnotations` on an annotation.

`AnnotationAssertion` is an axiom like any other. Its `annotationSubject` is
an IRI reference or an anonymous individual.
