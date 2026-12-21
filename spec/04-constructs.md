## Rules

Every construct of the structural specification is one JSON object with one
**construct key**. The key is the construct's name, spelled exactly as in the
structural specification and in Functional-Style Syntax. Its value holds the
construct's arguments **in Functional-Style Syntax order**:

```json
{"SubClassOf": [":Father", {"ObjectSomeValuesFrom": [":hasChild", ":Person"]}]}
```

Three rules turn any Functional-Style construct into OWL/JSON:

1. **One argument: a bare value.** A construct whose grammar has exactly one
   argument takes that argument directly, without an array:
   `{"ObjectComplementOf": ":Parent"}`.
2. **Otherwise: one flat array.** Every other construct takes an array of its
   arguments in order. This includes constructs that allow a variable number
   of arguments and happen to have one: `{"ObjectOneOf": [":Mary"]}`.
   The construct alone decides between rules 1 and 2, never the number
   of arguments present.
3. **Parentheses become arrays.** An argument that Functional-Style Syntax
   writes as a parenthesized list is a nested array. This happens only in
   `HasKey`. No other nesting is introduced.

Named entities, anonymous individuals and cardinalities are strings. Literals
have no keyword in Functional-Style Syntax. Their key is the name of their
structural class, `Literal`, and their items are the parts of the literal in
the order in which that syntax writes them (see *Literals*). The header is the only object
without a construct key.

Arrays preserve order and repetition as written, also where the structural
specification defines a set. Only the *canonical form* sorts them. `null`,
`true`, `false` and JSON numbers do not occur anywhere in a document (error
`E09`, or `E13` for a number in the place of a cardinality).

### The construct key comes first

The construct key MUST be the first member of its object, so that a streaming
reader knows the construct before it reads any content. These are the only
members that may follow it:

| Member | Allowed on | Value |
| --- | --- | --- |
| `annotations` | axioms, declarations included, and `Annotation` objects | non-empty array of `Annotation` objects |
| `graph` | axioms, declarations included, under the *named-graph extension* | IRI reference |

`annotations` and `graph` MAY appear in either order. Violations have their
own errors:

| Problem | Error | Example |
| --- | --- | --- |
| No construct key, or a member before it | `E07` | `{"annotations": […], "SubClassOf": […]}` |
| The first member is not a known construct name, or the construct is not allowed in this position | `E06` | `{"SubClassof": […]}` |
| A second construct key | `E18` | `{"SubClassOf": […], "EquivalentClasses": […]}` |
| The same construct key again | `E04` | `{"SubClassOf": […], "SubClassOf": […]}` |
| Any other member after the construct key | `E05` | `{"SubClassOf": […], "comment": "x"}` |

A missing key and a late key share one error on purpose: a streaming reader
fails on the first member, before it can know whether a construct key follows.

JSON itself gives member order no meaning ([RFC 8259 §4](https://www.rfc-editor.org/rfc/rfc8259#section-4)),
so software that rewrites OWL/JSON with a generic JSON library has to keep it.
Libraries that keep insertion order do, and so do libraries that sort
member names: every construct name starts with an uppercase ASCII letter,
which sorts before the lowercase `annotations` and `graph`. A library that
emits members in arbitrary order is not suitable for writing OWL/JSON.

### One encoding

This is the only encoding of constructs. An object with a `type` member
and named arguments, as in the first Editor's Draft of 17 December 2026, is
invalid: `E06` on an axiom line and `E05` in the header. So is a literal
written as an object with a `lexicalForm` member (`E06`).

## Notation in the tables

`CE` is a class expression, `OPE` an object property expression, `DPE` a data
property, `AP` an annotation property, `DR` a data range, `C` a class, `OP` an
object property and `DT` a datatype. `a` is an individual, `lt` a literal, `n`
a cardinality where it is an argument, `F` a constraining facet, `as` an annotation
subject and `av` an annotation value. `SOPE` is an `OPE` or an
`ObjectPropertyChain`. `DR¹` is a data range that must be unary. Annotations
are left out.

## Declarations

A declaration is written as the entity kind and the entity's IRI. The word
`Declaration` does not appear:

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `Declaration( Class( IRI ) )` | `{"Class": IRI}` |
| `Declaration( Datatype( IRI ) )` | `{"Datatype": IRI}` |
| `Declaration( ObjectProperty( IRI ) )` | `{"ObjectProperty": IRI}` |
| `Declaration( DataProperty( IRI ) )` | `{"DataProperty": IRI}` |
| `Declaration( AnnotationProperty( IRI ) )` | `{"AnnotationProperty": IRI}` |
| `Declaration( NamedIndividual( IRI ) )` | `{"NamedIndividual": IRI}` |

On an axiom line, these six keys always mean a declaration. They occur nowhere
else: inside an expression or another axiom a named entity is a plain string,
and an entity object there is an error (`E06`).

## Axioms

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `SubClassOf( CE₁ CE₂ )` | `{"SubClassOf": [CE₁, CE₂]}` |
| `EquivalentClasses( CE₁ … CEₙ )` | `{"EquivalentClasses": [CE₁, …, CEₙ]}`, n ≥ 2 |
| `DisjointClasses( CE₁ … CEₙ )` | `{"DisjointClasses": [CE₁, …, CEₙ]}`, n ≥ 2 |
| `DisjointUnion( C CE₁ … CEₙ )` | `{"DisjointUnion": [C, CE₁, …, CEₙ]}`, n ≥ 2 |
| `SubObjectPropertyOf( SOPE OPE )` | `{"SubObjectPropertyOf": [SOPE, OPE]}` |
| `EquivalentObjectProperties( OPE₁ … OPEₙ )` | `{"EquivalentObjectProperties": [OPE₁, …, OPEₙ]}`, n ≥ 2 |
| `DisjointObjectProperties( OPE₁ … OPEₙ )` | `{"DisjointObjectProperties": [OPE₁, …, OPEₙ]}`, n ≥ 2 |
| `InverseObjectProperties( OPE₁ OPE₂ )` | `{"InverseObjectProperties": [OPE₁, OPE₂]}` |
| `ObjectPropertyDomain( OPE CE )` | `{"ObjectPropertyDomain": [OPE, CE]}` |
| `ObjectPropertyRange( OPE CE )` | `{"ObjectPropertyRange": [OPE, CE]}` |
| `FunctionalObjectProperty( OPE )` | `{"FunctionalObjectProperty": OPE}` |
| `InverseFunctionalObjectProperty( OPE )` | `{"InverseFunctionalObjectProperty": OPE}` |
| `ReflexiveObjectProperty( OPE )` | `{"ReflexiveObjectProperty": OPE}` |
| `IrreflexiveObjectProperty( OPE )` | `{"IrreflexiveObjectProperty": OPE}` |
| `SymmetricObjectProperty( OPE )` | `{"SymmetricObjectProperty": OPE}` |
| `AsymmetricObjectProperty( OPE )` | `{"AsymmetricObjectProperty": OPE}` |
| `TransitiveObjectProperty( OPE )` | `{"TransitiveObjectProperty": OPE}` |
| `SubDataPropertyOf( DPE₁ DPE₂ )` | `{"SubDataPropertyOf": [DPE₁, DPE₂]}` |
| `EquivalentDataProperties( DPE₁ … DPEₙ )` | `{"EquivalentDataProperties": [DPE₁, …, DPEₙ]}`, n ≥ 2 |
| `DisjointDataProperties( DPE₁ … DPEₙ )` | `{"DisjointDataProperties": [DPE₁, …, DPEₙ]}`, n ≥ 2 |
| `DataPropertyDomain( DPE CE )` | `{"DataPropertyDomain": [DPE, CE]}` |
| `DataPropertyRange( DPE DR¹ )` | `{"DataPropertyRange": [DPE, DR¹]}` |
| `FunctionalDataProperty( DPE )` | `{"FunctionalDataProperty": DPE}` |
| `DatatypeDefinition( DT DR¹ )` | `{"DatatypeDefinition": [DT, DR¹]}` |
| `HasKey( CE ( OPE₁ … OPEₘ ) ( DPE₁ … DPEₙ ) )` | `{"HasKey": [CE, [OPE₁, …, OPEₘ], [DPE₁, …, DPEₙ]]}`, m + n ≥ 1 |
| `SameIndividual( a₁ … aₙ )` | `{"SameIndividual": [a₁, …, aₙ]}`, n ≥ 2 |
| `DifferentIndividuals( a₁ … aₙ )` | `{"DifferentIndividuals": [a₁, …, aₙ]}`, n ≥ 2 |
| `ClassAssertion( CE a )` | `{"ClassAssertion": [CE, a]}` |
| `ObjectPropertyAssertion( OPE a₁ a₂ )` | `{"ObjectPropertyAssertion": [OPE, a₁, a₂]}` |
| `NegativeObjectPropertyAssertion( OPE a₁ a₂ )` | `{"NegativeObjectPropertyAssertion": [OPE, a₁, a₂]}` |
| `DataPropertyAssertion( DPE a lt )` | `{"DataPropertyAssertion": [DPE, a, lt]}` |
| `NegativeDataPropertyAssertion( DPE a lt )` | `{"NegativeDataPropertyAssertion": [DPE, a, lt]}` |
| `AnnotationAssertion( AP as av )` | `{"AnnotationAssertion": [AP, as, av]}` |
| `SubAnnotationPropertyOf( AP₁ AP₂ )` | `{"SubAnnotationPropertyOf": [AP₁, AP₂]}` |
| `AnnotationPropertyDomain( AP IRI )` | `{"AnnotationPropertyDomain": [AP, IRI]}` |
| `AnnotationPropertyRange( AP IRI )` | `{"AnnotationPropertyRange": [AP, IRI]}` |

In `HasKey` both lists are always present, and at least one of them has an
element (error `E08`).

`DisjointUnion` follows the flat rule: the first element is the defined class
and all others are the disjoint classes, as in
`{"DisjointUnion": [":Parent", ":Mother", ":Father"]}`.

## Object property expressions

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `ObjectInverseOf( OP )` | `{"ObjectInverseOf": OP}` |
| `ObjectPropertyChain( OPE₁ … OPEₙ )` | `{"ObjectPropertyChain": [OPE₁, …, OPEₙ]}`, n ≥ 2 |

`ObjectPropertyChain` is allowed only as the first argument of
`SubObjectPropertyOf`:

```json
{"SubObjectPropertyOf": [{"ObjectPropertyChain": [":hasParent", ":hasParent"]}, ":hasGrandparent"]}
```

## Class expressions

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `ObjectIntersectionOf( CE₁ … CEₙ )` | `{"ObjectIntersectionOf": [CE₁, …, CEₙ]}`, n ≥ 2 |
| `ObjectUnionOf( CE₁ … CEₙ )` | `{"ObjectUnionOf": [CE₁, …, CEₙ]}`, n ≥ 2 |
| `ObjectComplementOf( CE )` | `{"ObjectComplementOf": CE}` |
| `ObjectOneOf( a₁ … aₙ )` | `{"ObjectOneOf": [a₁, …, aₙ]}`, n ≥ 1 |
| `ObjectSomeValuesFrom( OPE CE )` | `{"ObjectSomeValuesFrom": [OPE, CE]}` |
| `ObjectAllValuesFrom( OPE CE )` | `{"ObjectAllValuesFrom": [OPE, CE]}` |
| `ObjectHasValue( OPE a )` | `{"ObjectHasValue": [OPE, a]}` |
| `ObjectHasSelf( OPE )` | `{"ObjectHasSelf": OPE}` |
| `ObjectMinCardinality( n OPE [ CE ] )` | `{"ObjectMinCardinality": [n, OPE]}` or `{"ObjectMinCardinality": [n, OPE, CE]}` |
| `ObjectMaxCardinality( n OPE [ CE ] )` | `{"ObjectMaxCardinality": [n, OPE]}` or `{"ObjectMaxCardinality": [n, OPE, CE]}` |
| `ObjectExactCardinality( n OPE [ CE ] )` | `{"ObjectExactCardinality": [n, OPE]}` or `{"ObjectExactCardinality": [n, OPE, CE]}` |
| `DataSomeValuesFrom( DPE₁ … DPEₙ DR )` | `{"DataSomeValuesFrom": [DPE₁, …, DPEₙ, DR]}`, n ≥ 1 |
| `DataAllValuesFrom( DPE₁ … DPEₙ DR )` | `{"DataAllValuesFrom": [DPE₁, …, DPEₙ, DR]}`, n ≥ 1 |
| `DataHasValue( DPE lt )` | `{"DataHasValue": [DPE, lt]}` |
| `DataMinCardinality( n DPE [ DR¹ ] )` | `{"DataMinCardinality": [n, DPE]}` or `{"DataMinCardinality": [n, DPE, DR¹]}` |
| `DataMaxCardinality( n DPE [ DR¹ ] )` | `{"DataMaxCardinality": [n, DPE]}` or `{"DataMaxCardinality": [n, DPE, DR¹]}` |
| `DataExactCardinality( n DPE [ DR¹ ] )` | `{"DataExactCardinality": [n, DPE]}` or `{"DataExactCardinality": [n, DPE, DR¹]}` |

**Optional fillers.** In the six cardinality restrictions the filler is the
last element and may be left out, as in Functional-Style Syntax. The filler
is then `owl:Thing` or `rdfs:Literal`. Writing it explicitly is also allowed;
the canonical form leaves it out.

**Data quantifiers.** In `DataSomeValuesFrom` and `DataAllValuesFrom` the last
element is the data range, and every element before it is a data property. With
one property this is `{"DataSomeValuesFrom": [":hasAge", ":personAge"]}`, and
with two it is
`{"DataSomeValuesFrom": [":heightA", ":heightB", ":greaterThan"]}`.

## Data ranges

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `DataIntersectionOf( DR₁ … DRₙ )` | `{"DataIntersectionOf": [DR₁, …, DRₙ]}`, n ≥ 2 |
| `DataUnionOf( DR₁ … DRₙ )` | `{"DataUnionOf": [DR₁, …, DRₙ]}`, n ≥ 2 |
| `DataComplementOf( DR )` | `{"DataComplementOf": DR}` |
| `DataOneOf( lt₁ … ltₙ )` | `{"DataOneOf": [lt₁, …, ltₙ]}`, n ≥ 1 |
| `DatatypeRestriction( DT F₁ lt₁ … Fₙ ltₙ )` | `{"DatatypeRestriction": [DT, F₁, lt₁, …, Fₙ, ltₙ]}`, n ≥ 1 |

Facets and their values alternate, as in Functional-Style Syntax. A facet
without a value is an error (`E08`):

```json
{"DatatypeRestriction": ["xsd:integer", "xsd:minInclusive", {"Literal": ["0", "xsd:integer"]}, "xsd:maxInclusive", {"Literal": ["150", "xsd:integer"]}]}
```

### Arity of data ranges

The position of a data range fixes its arity, and there is no separate syntax
for it:

- In a data quantifier with *n* properties, the data range has arity *n*.
- In the data cardinalities, `DataPropertyRange` and `DatatypeDefinition`, the
  data range is unary.
- The operands of `DataIntersectionOf`, `DataUnionOf` and `DataComplementOf`
  have the arity of the whole range.
- `DataOneOf` and `DatatypeRestriction` are always unary. Using one where
  the arity is two or more is an error (`E25`).

A named datatype takes the arity of its position. `:greaterThan` in
the example above is therefore a binary datatype. Only an extended datatype
map can supply such a datatype, and whether the datatype really has that
arity is a question for a validator, not for the reader.

## Literals

| Functional-Style Syntax | OWL/JSON |
| --- | --- |
| `"abc"` | `{"Literal": ["abc"]}` |
| `"abc"^^DT` | `{"Literal": ["abc", DT]}` |
| `"abc"@tag` | `{"Literal": ["abc", "@tag"]}` |
| none (RDF 1.2 base direction) | `{"Literal": ["abc", "@tag", "rtl"]}` |

Literals take this form wherever they occur: in annotations, facets,
`DataOneOf`, `DataHasValue` and data property assertions. They occur nowhere
else (error `E06`) and take no `annotations` or `graph` (error `E05`). `graph`
on any other expression, or on an `Annotation`, is error `E20`. A literal is a
value and could never be in a graph, so there it is an unknown member like any
other.

## Annotations

An annotation is a construct like any other. `Annotation( AP av )` becomes
`{"Annotation": [AP, av]}`:

```json
{"SubClassOf": [":Man", ":Person"], "annotations": [{"Annotation": ["rdfs:comment", {"Literal": ["States that every man is a person."]}]}]}
```

The annotation value is an IRI reference, an anonymous individual or a
literal. Annotations of an axiom, and annotations of an annotation, go in the
`annotations` member, so annotations nest to any depth. In Functional-Style
Syntax they come before the other arguments. OWL/JSON moves them
behind the construct key, where they do not disturb the argument positions.
An absent `annotations` member means that there are none, and an empty array
is an error (`E08`). Ontology annotations use the same objects in the
header's `annotations` member.

A shorter form, `{"rdfs:comment": av}`, was considered. It was rejected
because its key would be a prefixed name that needs expansion, not a construct
name, which would break the one rule that holds for every other construct.
