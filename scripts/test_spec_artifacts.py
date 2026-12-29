"""Validate the OWL/JSON schemas and examples, pretty/line equivalence and member order."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator as Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMAS = {
    name: json.loads((ROOT / f"schema/owl-json-{name}.schema.json").read_text())
    for name in ("header", "axiom", "document")
}
for schema in SCHEMAS.values():
    Validator.check_schema(schema)
HEADER, AXIOM, DOCUMENT = (Validator(SCHEMAS[n]) for n in ("header", "axiom", "document"))
SIBLINGS = {"annotations", "graph"}
# Construct name -> the sibling members its definition allows. A construct's
# definition is the one whose name is also its single required member.
CONSTRUCTS = {
    name: set(body["properties"]) - {name}
    for name, body in SCHEMAS["axiom"]["$defs"].items()
    if body.get("required") == [name]
}
DEFINITIONS = SCHEMAS["axiom"]["$defs"]
LANGUAGE_TAG = Validator(DEFINITIONS["LanguageTag"])
IRI_REFERENCE = Validator(DEFINITIONS["IriReference"])
DIRECTIONS = {"ltr", "rtl"}
RDF = "http://www.w3.org/1999/02/22-rdf-syntax-ns#"
NEEDS_LANGUAGE = {
    form for name in ("langString", "dirLangString") for form in (f"rdf:{name}", f"<{RDF}{name}>")
}
LOCATION = Validator(SCHEMAS["header"]["$defs"]["Location"])
QUANTIFIERS = {"DataSomeValuesFrom", "DataAllValuesFrom"}
UNARY_ONLY = {"DataOneOf", "DatatypeRestriction"}
ARITY_CARRIERS = {"DataIntersectionOf", "DataUnionOf", "DataComplementOf"}


def utf16(name):
    """The RFC 8785 sort key of a member name."""
    return name.encode("utf-16-be")


def range_arity_errors(node, arity):
    if isinstance(node, str) or arity == 1:
        return []  # a named datatype takes its arity from its position
    name, value = next(iter(node.items()))
    if name in UNARY_ONLY:
        return ["E25"]
    if name not in ARITY_CARRIERS:
        return []
    return [e for x in (value if isinstance(value, list) else [value])
            for e in range_arity_errors(x, arity)]


def literal_errors(items):
    """Name the error in a literal's arguments. The schema rejects all of these too."""
    if not isinstance(items, list) or not 1 <= len(items) <= 3:
        return ["E08"]
    if not all(isinstance(item, str) for item in items):
        return ["E09"]
    _, *rest = items
    if not rest:
        return []
    if rest[0].startswith("@"):
        valid = LANGUAGE_TAG.is_valid(rest[0]) and (len(rest) == 1 or rest[1] in DIRECTIONS)
        return [] if valid else ["E12"]
    if len(rest) == 2 or rest[0] in DIRECTIONS or rest[0] in NEEDS_LANGUAGE:
        return ["E12"]
    return [] if IRI_REFERENCE.is_valid(rest[0]) else ["E10"]


def import_errors(entries):
    """Name the error in each import entry. The schema rejects all of these too."""
    errors = []
    for entry in entries:
        iri, locations = entry, None
        if isinstance(entry, list):
            if len(entry) < 2:
                errors.append("E26")
                continue
            iri, *locations = entry
        if not IRI_REFERENCE.is_valid(iri):
            errors.append("E10")
        elif not all(LOCATION.is_valid(location) for location in locations or []):
            errors.append("E26")
    return errors


def without_locations(header):
    """The header as equivalence and the canonical form see it."""
    if "imports" not in header:
        return header
    return {**header, "imports": [e[0] if isinstance(e, list) else e for e in header["imports"]]}


def key_errors(node):
    """Rules that a JSON Schema cannot state, or cannot name with an error code."""
    if isinstance(node, list):
        return [e for item in node for e in key_errors(item)]
    if not isinstance(node, dict):
        return []
    names = list(node)
    if not names or names[0] in SIBLINGS:
        return ["E07"]
    construct = names[0]
    if construct not in CONSTRUCTS:
        return ["E06"]
    errors = []
    for name in names[1:]:
        if name in CONSTRUCTS:
            errors.append("E18")
        elif name not in CONSTRUCTS[construct]:
            errors.append("E05")
    value = node[construct]
    if construct == "Literal":
        return errors + literal_errors(value)
    if construct in QUANTIFIERS and isinstance(value, list) and len(value) > 1:
        if not all(isinstance(p, str) for p in value[:-1]):
            errors.append("E06")
        errors += range_arity_errors(value[-1], len(value) - 1)
    if construct == "DatatypeRestriction" and isinstance(value, list):
        pairs = value[1:]
        if len(pairs) % 2 or any(isinstance(x, str) != (i % 2 == 0) for i, x in enumerate(pairs)):
            errors.append("E08")
    return errors + [e for child in node.values() for e in key_errors(child)]


def read(path):
    """The text with its line ends as they are, which `read_text` would change."""
    return path.read_bytes().decode("utf-8")


def load_unique(text):
    def pairs(items):
        if len({k for k, _ in items}) != len(items):
            raise ValueError("duplicate member name")
        return dict(items)
    return json.loads(text, object_pairs_hook=pairs)


def is_one_value(text):
    return json.JSONDecoder().raw_decode(text)[1] == len(text)


def check_lines(path):
    """Return the parsed lines, the schema messages and the named error codes."""
    lines = read(path).split("\n")
    assert lines.pop() == "", f"{path.name} must end with LF"
    # JSON whitespace can follow a value, and with it a carriage return. Alone
    # it does not end a line, so another value after it is one too many.
    values = [line.strip(" \t\r") for line in lines]
    if any("\r" in value and not is_one_value(value) for value in values):
        return [], [], ["E15"]
    header, *axioms = [load_unique(value) for value in values]
    messages = [e.message[:90] for e in HEADER.iter_errors(header)]
    # The pretty form has the same header, so its schema must agree.
    pretty = DOCUMENT.is_valid({**header, "axioms": []})
    expect(pretty == (not messages), f"{path.name}: header and document schemas disagree")
    codes = import_errors(header.get("imports", [])) + key_errors(header.get("annotations", []))
    for axiom in axioms:
        messages += [e.message[:90] for e in AXIOM.iter_errors(axiom)]
        codes += key_errors(axiom)
        if "graph" in axiom and "graph" not in header.get("extensions", []):
            codes.append("E20")
    return [header, *axioms], messages, codes


failures = []


def expect(condition, message):
    if not condition:
        failures.append(message)


# RFC 8785 sorts by UTF-16 code unit. Every construct name must sort before
# every sibling member, so that JCS puts the construct key first by itself.
for construct in CONSTRUCTS:
    expect(construct[0].isascii() and construct[0].isupper(), f"{construct}: not A-Z first")
    expect(all(utf16(construct) < utf16(s) for s in SIBLINGS), f"{construct}: sorts late in JCS")

# "@" must never start an IRI reference, or a language tag would be ambiguous.
for text in ("@", "@de", "@de:x", "@:x"):
    expect(not IRI_REFERENCE.is_valid(text), f"{text}: accepted as an IRI reference")

for text in ("units.ttl", "../a/units.ttl", "/units", "https://e/f/units.ttl?v=1",
             "file:///data/my%20units.ttl", "s3://example-bucket/onto/units.ttl"):
    expect(LOCATION.is_valid(text), f"{text}: rejected as a location")
for text in ("", "<units.ttl>", "my units.ttl", "a%2", "a\\b", "\u00fcnits.ttl"):
    expect(not LOCATION.is_valid(text), f"{text!r}: accepted as a location")

# The header uses short names only. Names from earlier drafts are unknown members.
HEADER_NAMES = {"owlJson", "extensions", "prefixes", "ontology", "version", "imports", "annotations"}
expect(set(SCHEMAS["header"]["properties"]) == HEADER_NAMES, "header schema: wrong member names")
expect(set(SCHEMAS["document"]["properties"]) == HEADER_NAMES | {"axioms"},
       "document schema: wrong member names")
OLD_HEADER_NAMES = {
    "type": "Ontology",
    "ontologyIRI": "<http://e/o>",
    "versionIRI": "<http://e/v>",
    "directlyImportsDocuments": ["<http://e/i>"],
    "ontologyAnnotations": [{"Annotation": ["rdfs:label", {"Literal": ["x"]}]}],
}
for name, value in OLD_HEADER_NAMES.items():
    expect(not HEADER.is_valid({"owlJson": "1", name: value}), f"header accepts {name}")
    expect(not DOCUMENT.is_valid({"owlJson": "1", name: value, "axioms": []}),
           f"pretty document accepts {name}")

used = set()
examples = [*(ROOT / "examples").glob("*.owj*"), *(ROOT / "examples/canonical").glob("*.owj*")]
for path in sorted(examples):
    expect(path.suffix in (".owj", ".owjl"), f"{path.name}: unknown extension")
    if path.suffix == ".owj":
        document = load_unique(read(path))
        messages, codes = [e.message[:90] for e in DOCUMENT.iter_errors(document)], []
        header = {k: v for k, v in document.items() if k != "axioms"}
        lines = check_lines(path.with_suffix(".owjl"))[0]
        line_header, *line_axioms = lines
        expect(without_locations(header) == without_locations(line_header)
               and document["axioms"] == line_axioms, f"{path.name}: differs from line form")
        expect(list(document)[-1] == "axioms", f"{path.name}: axioms is not last")
    else:
        lines, messages, codes = check_lines(path)
        # Header order is free, so a header in JCS order is the same header.
        jcs_header = dict(sorted(lines[0].items(), key=lambda item: utf16(item[0])))
        expect(HEADER.is_valid(jcs_header) and jcs_header == lines[0],
               f"{path.name}: header invalid in JCS order")
        if path.name != "primer.owjl":  # the Primer's import IRI is the W3C's own
            # Only the import IRI must not suggest a format. A location may.
            for iri in without_locations(lines[0]).get("imports", []):
                last = iri.strip("<>").rsplit("/", 1)[-1]
                expect("." not in last, f"{path.name}: import {iri} suggests a file format")
        for axiom in lines[1:]:
            # Every member name here is ASCII, so sort_keys is the JCS order.
            expect(not key_errors(json.loads(json.dumps(axiom, sort_keys=True))),
                   f"{path.name}: JCS order breaks construct-key-first")
            used.update(json.dumps(axiom).split('"'))
    expect(not messages and not codes, f"{path.name}: {messages[:2]} {codes}")
    print("valid   ", path.name)

expect(not list((ROOT / "examples/invalid").glob("*.owj")), "invalid examples are line documents")
invalid = sorted((ROOT / "examples/invalid").glob("*.owjl"))
expect(invalid, "no invalid examples")
for path in invalid:
    _, messages, codes = check_lines(path)
    expect(messages or codes, f"{path.name}: accepted")
    expect(not codes or codes[0] == path.name[:3], f"{path.name}: reported {codes}")
    print("rejected", path.name, codes[:1] or messages[:1])

if failures:
    sys.exit("failed:\n" + "\n".join(failures))
print(f"{len(CONSTRUCTS)} constructs, {len(set(CONSTRUCTS) & used)} used in the examples")
