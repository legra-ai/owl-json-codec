## Conformance classes

- An **OWL/JSON document** conforms when it satisfies every MUST in this
  specification that applies to documents.
- An **OWL/JSON reader** accepts every conforming document. It rejects every
  non-conforming input with one of the typed errors in *Errors*.
  It MUST NOT repair or skip invalid input.
- An **OWL/JSON writer** produces only conforming documents. A **canonical
  writer** produces the *canonical form*.
- A **graph-aware reader** additionally implements the
  *named-graph extension*.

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
2. Line 1 is the **header line**: an object with an
   `owlJson` member. See
   *Header*.
3. Every following line is an **axiom line**: exactly one axiom object. See
   *Constructs*.
4. Empty lines, whitespace-only lines and a second header line are errors.
5. A document with no axioms consists of the header line alone.
6. The order of axiom lines is the document order. Readers report axioms in
   that order. The structural specification treats the axioms of an ontology
   as a set, so order carries no meaning. It is preserved so that
   conversions are stable and diffs stay small.

A reader needs only the current line and the header's prefix table. It holds
no other state between lines. Anonymous individual labels are scoped to the
document, but resolving them is a matter of equality of labels, not of a
table (see *Anonymous individuals*).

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

"Equal as JSON" means same member names and values, and arrays with equal
elements in the same order, ignoring member order and whitespace. Both
documents must conform, so the construct key comes first in both. Converting between the two forms changes no value, no member and
no axiom order. Both forms use the file extension `.owj`; each has its own
media type (see *Media types and file extension*).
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
| `extensions` | non-empty array of distinct extension names | no | none; see *Named-graph extension* |
| `prefixes` | object mapping prefix labels to absolute IRIs | no | none: syntax only, as in Functional-Style Syntax |
| `ontologyIRI` | IRI reference | no | `ontologyIRI` |
| `versionIRI` | IRI reference | no; requires `ontologyIRI` | `versionIRI` |
| `directlyImportsDocuments` | non-empty array of IRI references | no | `directlyImportsDocuments` |
| `ontologyAnnotations` | non-empty array of `Annotation` | no | `ontologyAnnotations` |

An absent optional member means the association is empty. An empty array is
not allowed, so there is exactly one way to write an empty association.
The header contains no other members.

The header keeps named members rather than a construct key. Almost all of its
parts are optional, so positions would need placeholders, and `owlJson`
already identifies the object as an OWL/JSON header.

Member order inside the header line is not significant, so sorting it with JCS
for the *canonical form* conflicts with nothing. A writer SHOULD otherwise
write the members in the order of the table. Only the pretty form
has an ordering rule: `axioms` comes last. JCS would sort `axioms` first, so
JCS MUST NOT be applied to a pretty document as a whole. The canonical form is
always the line form and has no `axioms` member.

The `prefixes` member belongs to the header line, not to individual axiom
lines. It is the only way to declare a prefix, and it applies to every line of
the document, including the header itself.

## Media types and file extension

Each form has its own media type:

| Form | Media type |
| --- | --- |
| Pretty form (one JSON text) | `application/owl+json` |
| Line form (canonical JSON Lines) | `application/owl+jsonl` |

Both forms use the file extension `.owj`. A reader that is told the media type
still checks the first JSON value, as above, and rejects a document whose form
does not match.

## IANA considerations

This section holds one registration template per media type, following
[RFC 6838](https://www.rfc-editor.org/rfc/rfc6838).

### `application/owl+json`

- Type name: `application`
- Subtype name: `owl+json`
- Required parameters: none
- Optional parameters: none
- Encoding considerations: binary; the content is UTF-8 JSON text
  ([RFC 8259](https://www.rfc-editor.org/rfc/rfc8259))
- Security considerations: the content is data, not code. Reading a document
  does not require dereferencing any IRI it contains. A document can be large; readers
  should bound the memory they spend on it.
- Interoperability considerations: the content is one JSON text, the pretty
  form of OWL/JSON version `"1"`.
- Published specification: this document
- Applications that use this media type: OWL 2 ontology tools that exchange
  ontologies as JSON
- Fragment identifier considerations: none
- Additional information: file extension `.owj`; no magic number
- Person and email address to contact for further information: the editors
  of this document
- Intended usage: COMMON
- Restrictions on usage: none
- Author and change controller: the editors of this document

### `application/owl+jsonl`

- Type name: `application`
- Subtype name: `owl+jsonl`
- Required parameters: none
- Optional parameters: none
- Encoding considerations: binary; the content is UTF-8 JSON Lines, one JSON
  text per line, each line ended by LF
- Security considerations: as for `application/owl+json`. A reader can stream
  the content one line at a time and need not hold the document in memory.
- Interoperability considerations: the content is the canonical line form of
  OWL/JSON version `"1"`: a header line followed by one axiom per line.
- Published specification: this document
- Applications that use this media type: OWL 2 ontology tools that stream,
  hash or diff ontologies
- Fragment identifier considerations: none
- Additional information: file extension `.owj`; no magic number
- Person and email address to contact for further information: the editors
  of this document
- Intended usage: COMMON
- Restrictions on usage: none
- Author and change controller: the editors of this document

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
