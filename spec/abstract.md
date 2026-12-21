OWL/JSON is a JSON serialization of the [OWL 2 Structural
Specification](https://www.w3.org/TR/owl2-syntax/). Every structural construct
becomes one JSON object whose key is the construct's name and whose value holds
the arguments in Functional-Style Syntax order, as in
`{"SubClassOf": [":Father", ":Man"]}`. The line form is JSON Lines: a header line with the
prefixes and the ontology header, then exactly one axiom per line, so a reader
needs only the current line and the prefix table. A single-document "pretty"
form is defined as an exact equivalent. The format round-trips losslessly with
OWL 2 Functional-Style Syntax and OWL/XML, defines a canonical form, a line
document with fixed bytes, for diffing and hashing based on JCS (RFC 8785), and
reserves one extension point, a per-axiom `graph` member, for OWL over named
graphs.
