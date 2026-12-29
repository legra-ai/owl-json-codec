A reader stops at the first error and reports its code, the line number (line
form) or byte offset (pretty form), and the JSON path of the offending value.
"First" means first in the byte stream, so a reader never looks ahead to choose
between two codes. The header is the one exception, because its members may
come in any order (see *Errors in the header*). A reader MUST NOT skip an
invalid line and continue. The codes are stable across editorial revisions of
this specification.

| Code | Invalid input |
| --- | --- |
| `E01` | The first JSON value is not a header object (it has no `owlJson` member), or the document is empty. |
| `E02` | Encoding: a byte order mark outside a string (a reader skips one at the start), invalid UTF-8, an escaped lone surrogate, or a missing final line feed in the line form. |
| `E03` | `owlJson` names a version the reader does not implement. |
| `E04` | JSON syntax error, such as an unescaped control character in a string, or an object with two members of the same name. RFC 8259 leaves duplicate names undefined; OWL/JSON forbids them. |
| `E05` | An object has a member that is not allowed there: any member other than `annotations` and `graph` after a construct key, `annotations` on an expression, or an undefined header member such as `type` or `ontologyIRI`. |
| `E06` | The first member of a construct object is not a known construct name, or the construct is not allowed in this position. Examples are a data range where a class expression is required, `{"Class": …}` inside an expression, and an object that starts with the unknown name `lexicalForm`. |
| `E07` | The construct key is missing or late: the object is empty, or its first member is `annotations` or `graph`. |
| `E08` | Wrong arguments: too few or too many, an array where the construct takes a single value or the reverse, a facet without a value, a literal with no items or more than three, or an empty array where at least one element is required. `HasKey` needs at least one property across its two lists. |
| `E09` | A JSON `null`, `true`, `false` or number anywhere in the document, except a number in the place of a cardinality (`E13`). |
| `E10` | An IRI reference is not a `fullIri` or a `prefixedName`, the IRI is not absolute, or a prefixed name expands to something other than an absolute IRI. |
| `E11` | A prefixed name uses an undeclared prefix, a prefix label is not `PN_PREFIX`, or a standard prefix is bound to a non-standard IRI. |
| `E12` | A literal has an empty or invalid language tag, such as `"@"`; a direction without a language tag; a direction other than `ltr` or `rtl`; or the datatype `rdf:langString` or `rdf:dirLangString`. |
| `E13` | A cardinality is a JSON number, or a string other than decimal digits without leading zeros. |
| `E14` | An anonymous individual label does not match `BLANK_NODE_LABEL`. |
| `E15` | Line form: an empty or whitespace-only line, a second header line, more than one JSON value on a line (a carriage return alone does not end a line), or a header line with an `axioms` member. |
| `E16` | Pretty form: `axioms` is not the last member, or there is content after the closing brace. |
| `E17` | `version` without `ontology` in the header. |
| `E18` | A second construct key in one object. |
| `E19` | An `extensions` entry that the reader does not know, or a duplicate entry. |
| `E20` | A `graph` member in a document whose header does not declare the `graph` extension, or a `graph` member outside an axiom object. |
| `E21` | An OWL 2 reader, not asked to flatten, reads a header that declares the `graph` extension. |
| `E22` | Writer: the value cannot be expressed in the target syntax. This covers a literal with a base direction, or a `graph` without flattening, written to Functional-Style Syntax or OWL/XML. |
| `E23` | Canonical writer: labelling the anonymous individuals exceeded the writer's limit on work or memory. The document is valid (see *Cost and limits*). |
| `E24` | A configured resource limit was exceeded: line length, nesting depth, number of operands, number of prefixes, or the total length of the IRIs that prefixed names stand for. Readers MUST bound all of these, and the limits SHOULD be configurable. |
| `E25` | `DataOneOf` or `DatatypeRestriction` in a data range whose arity is two or more. |
| `E26` | An import entry is neither a string nor an array of an import IRI and at least one location, or a location is not a URL reference. Examples are `[]`, an array with only the import IRI, and a location in angle brackets. |

### Errors in the header

A reader reports the errors of a header in this order:

1. `E01` when the document is empty or its first JSON value is not an object,
   and `E02` when a second byte order mark comes before that value.
2. When the JSON itself has an error before any `owlJson` member: the first
   error in the byte stream. Such errors are syntax and repeated members
   (`E04`), encoding (`E02`), forbidden values (`E09`) and exceeded limits
   (`E24`). What follows them is not examined, so nothing can be said about
   `owlJson`.
3. `E01` when there is no `owlJson` member, and then the errors of its value:
   `E09` when it is not a string but a number, for example, and `E03` for an
   unknown version.
4. Of all other errors in the header, the one that comes first in the byte
   stream. An undeclared prefix is not reported when the `prefixes` member
   itself has an error, because the declaration may be in the part that could
   not be read.
5. `E17`, then the errors that concern the document as a whole: `E15` or `E16`
   for the wrong form or a header over several lines, then `E21`.

In the pretty form the header ends where the `axioms` member starts. A
document whose `owlJson` comes after `axioms` therefore has no `owlJson` in its
header, and the error is `E01`. Any other member after `axioms` is `E16`.

### Values of the wrong JSON type

| Position | Found | Error |
| --- | --- | --- |
| an array of arguments, `annotations`, `extensions`, `imports` or `axioms` | string or object | `E08` |
| the `prefixes` object | string or array | `E08` |
| a string: an IRI reference, individual, cardinality or literal item | array | `E08` |
| a string, as above | object | `E06`, or `E07` when the object has no construct key |
| a construct object | array | `E08` |
| a construct object that cannot be a string, such as a literal or an annotation | string | `E06` |
| an entry of `imports` | object | `E26` |
| an item of an import entry | array or object | `E26` |
| the first JSON value of the document | anything but an object | `E01` |
| an axiom line | string or array | `E15` |
| an element of `axioms` | string | `E06` |
| an element of `axioms` | array | `E08` |
| any of these, except the first value and a number as a cardinality | `null`, `true`, `false` or a number | `E09` |

### Import resolution and notices

Resolving imports is a separate step from reading a document, with its own codes.
`I02` to `I08` describe one failed attempt; `I01` reports the import as a whole
(see *Resolving imports*).

| Code | Import resolution failure |
| --- | --- |
| `I01` | Every attempt to load the import failed. It lists each attempt with its source, URL and code. |
| `I02` | The document loaded from a location declares an ontology IRI, but neither that nor its version IRI equals the import IRI. |
| `I03` | The syntax of the retrieved document is unknown or not supported. |
| `I04` | The access is not permitted: network fetching is not enabled, a document from the network leads to a `file:` URL, the URL contains credentials, or the caller's policy forbids it. |
| `I05` | A relative location has no base URL. |
| `I06` | A limit on redirects, import depth, number of documents or document size was exceeded. |
| `I07` | The document could not be retrieved, or it is not valid in its syntax. It carries the underlying error. |
| `I08` | The URL scheme is not supported by the reader or its caller. It names the scheme. |

| Notice | Meaning |
| --- | --- |
| `N01` | Named graphs flattened: an explicitly requested union of graphs. It reports the number of distinct graphs, counting the default graph when it holds an axiom. |
| `N02` | Import locations dropped: the target syntax cannot hold them. It lists each affected import IRI with its locations. |
| `N03` | An imported document declares no ontology IRI, so its identity could not be checked. It names the import IRI and the URL that was read. |
| `N04` | A document read from the import IRI itself, or through the caller's mapping, declares other IRIs. It names the import IRI, the URL that was read and the declared IRIs. |

Global restrictions of the structural specification (§11) are not syntax
errors. Examples are the restriction on simple roles and the restrictions on
the use of reserved vocabulary. Validating them is the job of a validator such
as `owl-profile-validator`, as it is for Functional-Style Syntax.
