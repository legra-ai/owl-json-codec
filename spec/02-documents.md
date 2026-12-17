# Documents

## Conformance classes

- An **OWL/JSON document** conforms when it satisfies every MUST in this
  specification that applies to documents.
- An **OWL/JSON reader** accepts every conforming document. It rejects every
  non-conforming input with one of the typed errors in [Errors](#errors).
  It MUST NOT repair or skip invalid input.
- An **OWL/JSON writer** produces only conforming documents. A **canonical
  writer** produces the [canonical form](#canonical-form).
- A **graph-aware reader** additionally implements the
  [named-graph extension](#named-graph-extension).

## Encoding

A document is a sequence of bytes in UTF-8 without a byte order mark. It MUST
NOT contain invalid UTF-8, and its JSON strings MUST NOT contain escaped lone
surrogates (`\ud800` to `\udfff` without a pair). A document contains no
U+000D CARRIAGE RETURN outside JSON strings. Inside JSON strings every control
character is escaped, as JSON requires.

## Line form (canonical)

The line form is [JSON Lines](https://jsonlines.org/):

1. The document is a sequence of lines. Each line is exactly one JSON object
   followed by one U+000A LINE FEED, including the last line. A line contains
   no unescaped U+000A.
2. Line 1 is the **header line**: an object with `"type": "Ontology"`. See
   [Header](#header).
3. Every following line is an **axiom line**: exactly one axiom object. See
   [Constructs](#constructs).
4. Empty lines, whitespace-only lines and a second header line are errors.
5. A document with no axioms consists of the header line alone.
6. The order of axiom lines is the document order. Readers report axioms in
   that order. The structural specification treats the axioms of an ontology
   as a set, so order carries no meaning. It is preserved so that
   conversions are stable and diffs stay small.

A reader needs only the current line and the header's prefix table. It holds
no other state between lines. Anonymous individual labels are scoped to the
document, but resolving them is a matter of equality of labels, not of a
table (see [Anonymous individuals](#anonymous-individuals)).

## Pretty form

The pretty form is a single JSON text: the header object with one additional
member, `axioms`, whose value is an array of axiom objects.

- `axioms` MUST be the last member of the object, so that a streaming reader
  has read the whole header before the first axiom. An object in which
  `axioms` is not last is an error.
- Insignificant whitespace (RFC 8259 §2) is allowed anywhere.
- Nothing but whitespace may follow the closing brace.

**Equivalence.** A pretty document *P* and a line document *L* are
equivalent when both of these hold:

- line 1 of *L*, parsed, is equal as JSON to *P* without its `axioms` member;
- for every *i*, line *i*+1 of *L*, parsed, is equal as JSON to element *i*
  of `P.axioms`, and both have the same number of axioms.

"Equal as JSON" means same member names and values, ignoring member order and
whitespace. Converting between the two forms changes no value, no member and
no axiom order. Both forms use the same media type and extension.
A reader tells them apart from the first JSON value: a header that contains
`axioms` starts a pretty document, and a header without `axioms` starts a line
document.

The pretty form is for people and for tools that want one JSON text. The
canonical form for hashing and diffing is always the line form.

## Header

The header line carries everything about the ontology that is not an axiom.

| Member | Value | Required | Structural association |
| --- | --- | --- | --- |
| `owlJson` | the string `"1"` | yes | none: format version |
| `type` | the string `"Ontology"` | yes | class `Ontology` |
| `extensions` | non-empty array of distinct extension names | no | none; see [Named-graph extension](#named-graph-extension) |
| `prefixes` | object mapping prefix labels to absolute IRIs | no | none: syntax only, as in Functional-Style Syntax |
| `ontologyIRI` | IRI reference | no | `ontologyIRI` |
| `versionIRI` | IRI reference | no; requires `ontologyIRI` | `versionIRI` |
| `directlyImportsDocuments` | non-empty array of IRI references | no | `directlyImportsDocuments` |
| `ontologyAnnotations` | non-empty array of `Annotation` | no | `ontologyAnnotations` |

An absent optional member means the association is empty. An empty array is
not allowed, so there is exactly one way to write an empty association.
Member order inside the header is not significant. A writer SHOULD write the
members in the order of the table. The header contains no other members.

The `prefixes` member belongs to the header line, not to individual axiom
lines. It is the only way to declare a prefix, and it applies to every line of
the document, including the header itself.

## Media type and file extension

The media type is `application/owl+json` for both forms, and the file
extension is `.owj`. Registration with IANA requires a template following
[RFC 6838](https://www.rfc-editor.org/rfc/rfc6838). The registration needs
to address one point: the `+json` structured syntax suffix
([RFC 6839 §3.1](https://www.rfc-editor.org/rfc/rfc6839#section-3.1))
describes content that is a single JSON text, which is true of the pretty
form but not of the line form. A generic JSON processor given a line document
under this media type will not parse it as one value.

## Versioning

The header member `owlJson` holds the format version as a string. This
document defines version `"1"`.

- A reader MUST reject a document whose `owlJson` value it does not
  implement (error `E03`). There is no "best effort" reading of a newer
  version.
- A change that a version 1 reader would reject, or would read differently,
  needs a new version string.
- Optional features that a reader must know about are signalled in the
  header's `extensions` array, not by a version change. A reader rejects an
  extension name it does not know (error `E19`).
