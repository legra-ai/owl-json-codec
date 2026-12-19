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

```json
{"owlJson":"1","prefixes":{"":"http://example.org/people#"},"ontology":"<http://example.org/people>","version":"<http://example.org/people/2.0>","imports":["<http://example.org/units>"],"annotations":[{"Annotation":["rdfs:label",{"Literal":["People","@en"]}]}]}
```

| Member | Value | Required | Structural association |
| --- | --- | --- | --- |
| `owlJson` | the string `"1"` | yes | none: format version |
| `extensions` | non-empty array of distinct extension names | no | none; see *Named-graph extension* |
| `prefixes` | object mapping prefix labels to absolute IRIs | no | none: syntax only, as in Functional-Style Syntax |
| `ontology` | IRI reference | no | `ontologyIRI` |
| `version` | IRI reference | no; requires `ontology` | `versionIRI` |
| `imports` | non-empty array of IRI references | no | `directlyImportsDocuments` |
| `annotations` | non-empty array of `Annotation` objects | no | `ontologyAnnotations` |

An absent optional member means the association is empty. An empty array is
not allowed, so there is exactly one way to write an empty association.
The header contains no other members. The association names themselves, such
as `ontologyIRI` or `directlyImportsDocuments`, are not accepted as member
names (error `E05`).

`imports` holds only what the ontology itself states. The structural
specification also has a derived association named `imports`, the transitive
closure of all imports. That closure is computed and never written in a document.

`annotations` in the header annotates the ontology. On an axiom it annotates that
axiom. Both hold the same `Annotation` objects. They cannot be confused:
the header is the object with `owlJson`, and every annotated axiom starts with
its construct key.

The header keeps named members rather than a construct key. Almost all of its
parts are optional, so positions would need placeholders, and `owlJson`
already identifies the object as an OWL/JSON header.

Member order inside the header is not significant, so sorting the header line
with JCS for the *canonical form* conflicts with nothing. The sorted order is
`annotations`, `extensions`, `imports`, `ontology`, `owlJson`, `version`. The
construct-key-first rule does not apply to the header, so a header
may start with `annotations`. A reader reads the whole header before it
interprets any of it, because `prefixes` may come after the members that use
them. A writer SHOULD otherwise write the members in the order of the table.

Only the pretty form has an ordering rule: `axioms` comes last. JCS would put
`axioms` directly after `annotations`, before the other header members, so JCS
MUST NOT be applied to a pretty document as a whole. The canonical form is
always the line form and has no `axioms` member.

The `prefixes` member belongs to the header line, not to individual axiom
lines. It is the only way to declare a prefix, and it applies to every line of
the document, including the header itself.

## Resolving imports

Each entry of `imports` is an IRI that identifies an ontology document, as in
the structural specification,
[§3.4](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Imports). It says
nothing about the syntax of that document. An OWL/JSON ontology can import an
ontology that is published only as RDF/XML, and the reverse.

- **Converters** MUST preserve every import IRI unchanged. Converting an
  ontology to OWL/JSON does not turn its imports into `.owj` IRIs.
- **Over HTTP**, a reader that follows imports SHOULD send an `Accept` header
  ([RFC 9110 §12.5.1](https://www.rfc-editor.org/rfc/rfc9110#section-12.5.1))
  that prefers `application/owl+jsonl`, then `application/owl+json`, then the
  other OWL syntaxes it supports:

  ```text
  Accept: application/owl+jsonl, application/owl+json;q=0.9, application/rdf+xml;q=0.5
  ```

- **Local documents.** A caller MAY map an import IRI to another location, for
  example `<http://example.org/units>` to the local file `units.owj`. This is
  the redirection that the structural specification allows in
  [§3.2](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Ontology_Documents),
  and §3.4 notes that it does not change the importing document. As §3.2
  requires, the result MUST be the same as if the document had been accessed
  through the import IRI itself.
- **Syntax.** The syntax of an imported document comes from the media type of
  the response or from the caller's mapping. A reader MUST NOT derive it from
  the suffix of an IRI. If neither source gives a supported syntax, resolving
  that import fails with an error. The reader does not guess.

After loading, §3.2 applies as for any OWL 2 tool: the ontology IRI or the
version IRI of the imported ontology SHOULD equal the import IRI, whatever
location it was read from. Reading a single document never requires following its
imports.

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
