## Why a new format

OWL 2 has normative or informative exchange syntaxes for RDF graphs (via the
[Mapping to RDF Graphs](https://www.w3.org/TR/owl2-mapping-to-rdf/)), for the
[Functional-Style Syntax](https://www.w3.org/TR/owl2-syntax/), for
[OWL/XML](https://www.w3.org/TR/owl2-xml-serialization/) and for the
[Manchester Syntax](https://www.w3.org/TR/owl2-manchester-syntax/). It has no
standard JSON serialization of its own. The question has come up on W3C
mailing lists more than once without producing one:

- In April 2011 Chris Mungall asked on public-rdf-wg whether there was "a
  de-facto standard way of serializing OWL2 as JSON" (as quoted in the
  replies). In the quoted replies, one participant wrote that he was "not aware of any OWL2/JSON serialization",
  and the discussion turned to how a JSON format for OWL should relate to RDF
  blank nodes ([0244](https://lists.w3.org/Archives/Public/public-rdf-wg/2011Apr/0244.html),
  [0246](https://lists.w3.org/Archives/Public/public-rdf-wg/2011Apr/0246.html)).
  This was a participant's view, not a resolution of the working group. The
  thread ended without a result.
- In October 2016 Chris Mungall reopened the topic on public-owl-dev as
  "OWL2 serialized as JSON?" ([0000](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0000.html)).
  He noted that a JSON-LD context for OWL 2 "exposes too much of the RDF
  mapping of OWL", and pointed to obographs as an alternative for
  bioinformatics.
  - Michael Schneider replied that if a JSON serialization were modelled on
    the Functional Syntax, as the XML serialization was, he "would expect this
    to be relatively straightforward"
    ([0001](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0001.html)).
  - Mungall agreed, and raised the open design question of how
    "S-expressiony" the mapping should be (positional arguments, as in
    OWL/XML) versus using named parameters. He favoured named parameters
    ([0003](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0003.html)).
    Simon Spero called named parameters "the most obvious choice", with a
    `type` member and property names taken from the OWL API
    ([0005](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0005.html)).
    Phillip Lord reported a format that was "both s-expressiony and named
    parameters"
    ([0010](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0010.html)).
  - Ignazio Palmisano suggested a pluggable OWL API format
    ([0004](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0004.html)).
    Alan Ruttenberg supported "a native owl syntax for JSON, designed to be
    easy to parse"
    ([0007](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0007.html)).
  - Mungall then separated the options
    ([0008](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/0008.html)).
    Option 1 was "a TBD native JSON serialization whose structure directly
    follows functional/abstract syntax. Ideally this would be blessed by
    W3C". Option 2 was obographs, which is "semantically equivalent or a
    subset of OWL" and "does not structurally mirror either RDF graphs or
    functional syntax". He wrote: "I would be very supportive of 1."

The 2016 thread ended without a decision
([thread index](https://lists.w3.org/Archives/Public/public-owl-dev/2016OctDec/thread.html)).
OWL/JSON is Mungall's option 1, modelled on the Functional Syntax as Schneider
described. On the open question of positional or named arguments it
departs from the preference voiced in the thread. Arguments are positional, in
Functional-Style Syntax order, because that makes documents compact and
readable: the sample ontology of the OWL 2 Primer takes 6,440 bytes, against
13,568 bytes in this specification's first draft, which named every argument.
The construct name is the object's key, so no separate `type` member is
needed.

## Design goals

1. **Exact mirror of the structural specification.** There is one JSON object
   per structural construct. Its key is the construct's name, such as
   `SubClassOf` or `ObjectSomeValuesFrom`, and its value holds the arguments in
   the order of Functional-Style Syntax. Anyone who knows that syntax can read
   and write OWL/JSON. Nothing in the structural specification is left out.
2. **Lossless round trip.** A conforming reader and writer can convert any
   ontology document between OWL/JSON, Functional-Style Syntax and OWL/XML
   without loss of structure. This covers axiom annotations, nested
   annotations, anonymous individuals and their scope, typed and
   language-tagged literals, declarations, imports, and the ontology IRI and
   version IRI. Import locations, which are not part of the
   ontology, exist only in OWL/JSON. RDF 1.2 base direction is preserved in OWL/JSON; see
   *Literals* for what happens when the target syntax cannot
   express it.
3. **Real streaming.** In the canonical form, every line is a complete JSON
   text. Memory use is bounded by the longest line plus the prefix table,
   never by the size of the ontology.
4. **Deterministic canonical form**, for diffing and content hashing.
5. **Strict.** Every input is either a valid document or rejected with a
   typed error. Nothing is silently ignored.

## Name and identifiers

The format is named **OWL/JSON**, by analogy with the W3C's OWL/XML. The
alternative "JSON-OWL" was considered and rejected.

| Item | Value |
| --- | --- |
| Format name | OWL/JSON |
| Media types | `application/owl+json` (pretty form), `application/owl+jsonl` (canonical line form) |
| File extensions | `.owj` (pretty form), matching `.ofn` (Functional), `.owx` (OWL/XML) and `.omn` (Manchester); `.owjl` (canonical line form), as `.jsonl` is to `.json` |
| Format version | `1`, in the header member `owlJson` |
| Reference implementation | Rust crate [`owl-json-codec`](https://crates.io/crates/owl-json-codec) |

## Notation

The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT,
RECOMMENDED, NOT RECOMMENDED, MAY and OPTIONAL in this document are to be
interpreted as described in BCP 14 ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)) when, and only when, they
appear in all capitals, as shown here.

"Structural specification" means
[OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax (Second Edition)](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/).
"JSON" means [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) JSON. A
"member" is a name/value pair of a JSON object.
