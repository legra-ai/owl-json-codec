## Conformance classes

- An **OWL/JSON document** conforms when it satisfies every MUST in this
  specification that applies to documents.
- An **OWL/JSON reader** accepts every conforming document. It rejects every
  non-conforming input with one of the typed errors in *Errors*.
  It MUST NOT repair or skip invalid input. A byte order mark at the start is
  the one exception (see *Encoding*).
- An **OWL/JSON writer** produces only conforming documents. A **canonical
  writer** produces the *canonical form*.
- A **graph-aware reader** additionally implements the
  *named-graph extension*.

## Encoding

A document is a sequence of bytes in UTF-8 without a byte order mark. It MUST
NOT contain invalid UTF-8, and its JSON strings MUST NOT contain escaped lone
surrogates (`\ud800` to `\udfff` without a pair). Inside JSON strings every
control character is escaped, as JSON requires. That includes U+000D CARRIAGE
RETURN: an unescaped one in a string is an error (`E04`). Between tokens it is
insignificant whitespace, as RFC 8259 §2 says. A document can therefore have
Windows line ends, as Git writes them on Windows when it checks out a text file.

A writer SHOULD end lines with U+000A LINE FEED alone. The canonical form has no
U+000D outside strings.

A writer MUST NOT write a byte order mark (U+FEFF at the start). A reader skips
one byte order mark at the very start of its input instead of reporting an
error, as [RFC 8259 §8.1](https://www.rfc-editor.org/rfc/rfc8259#section-8.1)
allows. The mark is no part of the document, but it counts in the positions of
errors. U+FEFF anywhere else outside a JSON string is an error (`E02`), and so
is a second one at the start. Inside a string it is a character like any other.

## Line form

The line form is [JSON Lines](https://jsonlines.org/). It is not the same as
the *canonical form*: every canonical document is a line document, but most
line documents are not canonical. They may use prefixes, for example, and keep
the axioms in any order.

1. The document is a sequence of lines. Each line is exactly one JSON object
   followed by one U+000A LINE FEED, including the last line. A line contains
   no unescaped U+000A. Spaces, tabs and U+000D CARRIAGE RETURN are allowed before
   and after the object and between its tokens, so a line can end with U+000D
   U+000A. U+000D alone does not end a line. The canonical form has no
   whitespace between tokens.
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

A header that spans several lines, or that follows an empty line, is an error
(`E15`), unless it is the header of a pretty document.

## Pretty form

The pretty form is a single JSON text: the header object with one additional
member, `axioms`, whose value is an array of axiom objects.

- `axioms` MUST be the last member of the object, so that a streaming reader
  has read the whole header before the first axiom. An object in which
  `axioms` is not last is an error.
- Insignificant whitespace (RFC 8259 §2) is allowed anywhere. None is required: a
  pretty document may stand on one line, and the final line feed is optional.
- Nothing but whitespace may follow the closing brace.

**Equivalence.** A pretty document *P* and a line document *L* are
equivalent when both of these hold:

- line 1 of *L*, parsed, is equal as JSON to *P* without its `axioms` member,
  after removing import locations from both (see *Import entries*);
- for every *i*, line *i*+1 of *L*, parsed, is equal as JSON to element *i*
  of `P.axioms`, and both have the same number of axioms.

"Equal as JSON" means same member names and values, and arrays with equal
elements in the same order, ignoring member order and whitespace. Both
documents must conform, so the construct key comes first in both. Removing
locations turns the entry `["<…>", "units.ttl"]` into `"<…>"`. Locations do not
affect equivalence, but a converter between the two forms MUST keep them. That
conversion changes no value, no member and no axiom order. Each form has its
own file extension and its own media type (see *Media types and file
extensions*). A reader tells them apart from the first JSON value: a header
that contains `axioms` starts a pretty document, and a header without `axioms`
starts a line document. The number of lines does not matter:
`{"owlJson":"1","axioms":[]}` is a pretty document. When the caller has stated
the form, a document in the other form is an error: `E15` for a pretty document
read as lines, and `E16` for a line document read as pretty.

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
| `imports` | non-empty array of import entries: an IRI reference, or an array of an IRI reference and locations (see *Import entries*) | no | `directlyImportsDocuments`; locations have none |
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

## Import entries

Each entry of `imports` has one of two forms:

| Entry | Meaning |
| --- | --- |
| `"<http://example.org/units>"` | the import IRI alone |
| `["<http://example.org/units>", "units.ttl", "https://example.org/files/units.ttl"]` | the import IRI, then one or more locations to fetch it from, in order of preference |

The **import IRI** identifies an ontology document, as in the structural
specification, [§3.4](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Imports).
Any absolute IRI is allowed, including a URL of a file:
`"<https://example.org/files/units.ttl>"` and `"<file:///data/units.ttl>"` are
import IRIs like any other. Many ontology IRIs cannot be retrieved, though, or do
not lead to the ontology. Locations solve that: the import keeps the real
ontology IRI and also says where the file is.

A **location** is a URL reference
([RFC 3986 §4.1](https://www.rfc-editor.org/rfc/rfc3986#section-4.1)):

- It is written without angle brackets, and it is never a prefixed name:
  `ex:units` is a URL with the scheme `ex`. Characters outside the URL
  grammar, such as spaces, are percent-encoded.
- It may be relative. The base is the URL from which the containing document was
  retrieved, after any redirects
  ([RFC 3986 §5.1](https://www.rfc-editor.org/rfc/rfc3986#section-5.1)). When there
  is none, for example when reading from a pipe, the caller supplies a base.
  Without one, the attempt fails with `I05`.
- Writers SHOULD use relative locations for files that are kept with the
  document. They keep working when the files are moved together or published.
  An absolute `file:` URL ties the document to one machine.
- A Windows path such as `C:/data/units.ttl` is not a relative location: it parses
  as a URL with the scheme `c`. Write `file:///C:/data/units.ttl`.

**`file:` URLs and relative references.** The part between `//` and the next `/` is
a host, not a directory ([RFC 8089](https://www.rfc-editor.org/rfc/rfc8089)):

| Written | Meaning |
| --- | --- |
| `file:///data/units.ttl` | absolute, with an empty host: the file `/data/units.ttl` on this machine |
| `file://server/data/units.ttl` | the file `/data/units.ttl` on the host `server` |
| `file://units.ttl` | a common mistake: the host `units.ttl` and no file name |
| `units.ttl` | relative: next to the containing document |

There is no relative `file:` URL. To name a file next to the document, write the
relative reference alone. It resolves against the document's own URL:

| Location | In `/data/family.owj` | In `https://example.org/onto/family.owj` |
| --- | --- | --- |
| `units.ttl` | `file:///data/units.ttl` | `https://example.org/onto/units.ttl` |
| `../shared/units.ttl` | `file:///shared/units.ttl` | `https://example.org/shared/units.ttl` |

An import IRI is never relative. Only locations can be.

**URL schemes.** A location, or an import IRI that is fetched directly, may use any
URL scheme. This document defines the behaviour for `https`, `http` and `file`.

- Any other scheme, such as `s3://example-bucket/onto/units.ttl`, is valid in a
  document. It is fetched only if the reader or its caller provides support for that
  scheme. Otherwise the attempt fails with `I08` and the reader tries the next
  one. An unsupported scheme is never a reason to reject the document.
- `s3` is a widely used convention, not a scheme in the
  [IANA registry](https://www.iana.org/assignments/uri-schemes/uri-schemes.xhtml). In
  it, the host is the bucket and the path, without its leading `/`, is the object key.
- Credentials, region and endpoint come from the caller, never from the document.
- Relative locations resolve in the same way for every scheme with this `//` structure. In
  `s3://example-bucket/onto/family.owj`, `units.ttl` means
  `s3://example-bucket/onto/units.ttl` and `../shared/units.ttl` means
  `s3://example-bucket/shared/units.ttl`. Any number of `../` stays in the same bucket. Some
  URL libraries resolve relative references only for schemes they know, so
  readers MUST apply RFC 3986 §5.2 to `s3` as well.

An entry array that is empty, holds only the import IRI, or has an item that is not a
valid location is an error (`E26`). An import with no locations is
always written as a plain string. Two entries with the same import IRI, after
prefix expansion, are one import, and their locations are tried in document order.

Locations are retrieval hints. They are not part of the OWL 2 ontology, and
ignoring them does not change its meaning, so they need no `extensions` entry.
No other OWL 2 syntax can hold them. A converter to another syntax
writes only the import IRI and MUST report notice `N02`.
It MUST NOT drop locations silently. A tool that saves
the document elsewhere should adjust its relative locations or warn about them.

## Resolving imports

Reading a document never requires following its imports. When the caller asks for
it, a reader tries these sources in order:

1. the caller's own mapping for the import IRI, if there is one;
2. the entry's locations, in the order written;
3. the import IRI itself.

The first attempt that succeeds ends the search. When an attempt fails, for any
reason, the reader records it and tries the next. If all fail, resolving the
import fails with `I01`, which lists every attempt in order with its source, URL
and code. After a success, the reader SHOULD still make the failed attempts
available to the caller, because they often point to a stale location.

This is the redirection that the structural specification allows in
[§3.2](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Ontology_Documents): a
tool may access an ontology document through a different IRI than its own. §3.4
notes for a local cache that this does not change the importing document.

**Over HTTP**, a reader SHOULD send an `Accept` header
([RFC 9110 §12.5.1](https://www.rfc-editor.org/rfc/rfc9110#section-12.5.1))
that prefers `application/owl+jsonl`, then `application/owl+json`, then the
other OWL syntaxes it supports:

```text
Accept: application/owl+jsonl, application/owl+json;q=0.9, application/rdf+xml;q=0.5
```

**Identity.** A location can easily point to the wrong file, so a reader compares
the import IRI with the ontology IRI and the version IRI of the document it loaded:

| The loaded document declares | From a location | From the import IRI itself or the caller's mapping |
| --- | --- | --- |
| the import IRI, as its ontology IRI or version IRI | accepted | accepted |
| no ontology IRI | accepted with notice `N03` | accepted with notice `N03` |
| other IRIs only | attempt fails with `I02` | accepted with notice `N04` |

The structural specification allows each acceptance. By §3.2, a document without an
ontology IRI MAY be accessible via any IRI. For other documents, §3.2 says only that
they SHOULD be accessible via their version IRI, or via their ontology IRI when
they have no version IRI or are the current version. It does not forbid access via
a further IRI, such as the URL of a file, and §3.4 defines an import as the IRI
of a document. A plain import of `<file:///data/units.ttl>` therefore works
when that file declares `<http://example.org/units>`. The notice tells
the caller that the two differ.

The rule for locations is stricter than OWL 2. An entry with
locations states which ontology it expects, so a file that declares another one
is the wrong file.

**Syntax.** The syntax of a retrieved document is determined as follows:

1. The caller's mapping decides, when it states the syntax.
2. Otherwise the media type decides, when it is useful. It is the one that the HTTP
   response, or the store behind another scheme, gives for the document. It is
   not useful when it is absent, `text/plain`, `application/octet-stream` or
   `binary/octet-stream`, which some object stores use by default. Local files
   have none.
3. Otherwise, as a last resort, the file name suffix decides. It is taken from the
   path of the URL that was read, whether that URL came from the mapping, a location
   or the import IRI:

   | Suffix | Syntax |
   | --- | --- |
   | `.owj`, `.owjl` | OWL/JSON; the first JSON value decides the form |
   | `.ofn` | Functional-Style Syntax |
   | `.owx` | OWL/XML |
   | `.omn` | Manchester Syntax |
   | `.ttl` | Turtle |
   | `.rdf`, `.owl` | RDF/XML, as the [OWL Web Ontology Language Reference, §2.3](https://www.w3.org/TR/owl-ref/#MIMEType) recommends |

4. Otherwise the syntax is unknown and the attempt fails with `I03`. The reader does
   not guess from the content.

These rules apply to every URL scheme. The suffix never overrides the mapping or a useful media type. A server may
answer a request for `<http://example.org/units.owl>` with
`application/owl+jsonl`, and the document is then OWL/JSON. The suffix of an import
IRI is thus no statement about syntax by the importing ontology: an OWL/JSON
ontology can import an ontology that is published only as RDF/XML, and the
reverse. Converters MUST preserve every import IRI unchanged.

Plain imports of files work by these rules. `"<file:///data/units.ttl>"` is read as
Turtle, and so is `"<https://example.org/files/units.ttl>"` served as `text/plain`.
Both are subject to the *Security considerations* below.

## Security considerations

Imports let a document name resources for a reader to fetch. The document may be
hostile, so these rules apply to locations, import IRIs and redirects alike:

- **No network by default.** A reader MUST NOT fetch anything over the network
  unless the caller has enabled it. Otherwise opening a document could reveal
  that it was read, or reach servers on a private network. Every scheme
  that leads to another machine counts as network access, including `s3`. A caller that enables
  fetching SHOULD be able to restrict schemes, hosts, buckets and address ranges.
- **Credentials.** A reader MUST NOT use the caller's credentials for a host or
  bucket that the caller has not allowed them for, whichever document names it and
  also after a redirect. A document from the network could otherwise read
  private data with the caller's rights. Readers MUST NOT take credentials
  from a document, including user information in a URL such as
  `https://user:secret@example.org/`; that attempt fails with `I04`.
- **No step from network to local files.** A document retrieved over the network,
  and anything it imports, MUST NOT cause a `file:` URL to be read, whether as
  a location, as an import IRI or through a redirect. Only the caller's own mapping
  may lead from such a document to a local file.
- **Local documents.** A local document can name any file that its reader may read,
  and on some systems a `file:` URL with a host opens a network connection. Readers MUST
  treat a `file:` URL with a host other than `localhost` as network access.
  They SHOULD let the caller limit local reads to given directories.
- **Limits.** Readers MUST bound the number of redirects, the depth of imports, the
  number of imported documents and the size of each document. Exceeding a limit
  fails with `I06`.
- **Cycles.** Import cycles are legal in OWL 2. A reader MUST load each import IRI
  at most once per import closure, so that a cycle ends.
- **Hashes do not cover locations.** The *Canonical form* leaves locations out. Two
  documents with the same hash can name different locations, so a verified hash
  says nothing about where imports are fetched from.

An attempt that these rules forbid fails with `I04`, without any access.

## Media types and file extensions

Each form has its own media type and its own file extension:

| Form | Media type | File extension |
| --- | --- | --- |
| Pretty form (one JSON text) | `application/owl+json` | `.owj` |
| Line form (JSON Lines) | `application/owl+jsonl` | `.owjl` |

A writer MUST give a file the extension of its form, so that people and
line-oriented tools know the form without opening the file. A reader that is
told the media type still checks the first JSON value, as above, and rejects a
document whose form does not match. A reader does not take the form from the
file extension: the first JSON value decides, and a file whose extension names
the other form is read in the form it has.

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
  should bound the memory they spend on it. A document can name URLs from which
  its imports may be fetched, including `file:` URLs. Fetching is off unless the
  caller enables it, a document from the network must not cause local files to
  be read, and redirects, depth, size and cycles are bounded. See *Security
  considerations* in this document.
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
- Interoperability considerations: the content is the line form of
  OWL/JSON version `"1"`: a header line followed by one axiom per line.
- Published specification: this document
- Applications that use this media type: OWL 2 ontology tools that stream,
  hash or diff ontologies
- Fragment identifier considerations: none
- Additional information: file extension `.owjl`; no magic number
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
