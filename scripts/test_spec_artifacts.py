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


def load_unique(text):
    def pairs(items):
        if len({k for k, _ in items}) != len(items):
            raise ValueError("duplicate member name")
        return dict(items)
    return json.loads(text, object_pairs_hook=pairs)


def check_lines(path):
    """Return the parsed lines, the schema messages and the named error codes."""
    lines = path.read_text(encoding="utf-8").split("\n")
    assert lines.pop() == "", f"{path.name} must end with LF"
    header, *axioms = [load_unique(line) for line in lines]
    messages = [e.message[:90] for e in HEADER.iter_errors(header)]
    codes = key_errors(header.get("ontologyAnnotations", []))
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

used = set()
for path in sorted((ROOT / "examples").glob("*.owj")):
    if path.name.endswith(".pretty.owj"):
        document = load_unique(path.read_text(encoding="utf-8"))
        messages, codes = [e.message[:90] for e in DOCUMENT.iter_errors(document)], []
        header = {k: v for k, v in document.items() if k != "axioms"}
        lines = check_lines(path.with_name(path.name.replace(".pretty", "")))[0]
        expect([header, *document["axioms"]] == lines, f"{path.name}: differs from line form")
        expect(list(document)[-1] == "axioms", f"{path.name}: axioms is not last")
    else:
        lines, messages, codes = check_lines(path)
        for axiom in lines[1:]:
            # Every member name here is ASCII, so sort_keys is the JCS order.
            expect(not key_errors(json.loads(json.dumps(axiom, sort_keys=True))),
                   f"{path.name}: JCS order breaks construct-key-first")
            used.update(json.dumps(axiom).split('"'))
    expect(not messages and not codes, f"{path.name}: {messages[:2]} {codes}")
    print("valid   ", path.name)

invalid = sorted((ROOT / "examples/invalid").glob("*.owj"))
expect(invalid, "no invalid examples")
for path in invalid:
    _, messages, codes = check_lines(path)
    expect(messages or codes, f"{path.name}: accepted")
    expect(not codes or codes[0] == path.name[:3], f"{path.name}: reported {codes}")
    print("rejected", path.name, codes[:1] or messages[:1])

if failures:
    sys.exit("failed:\n" + "\n".join(failures))
print(f"{len(CONSTRUCTS)} constructs, {len(set(CONSTRUCTS) & used)} used in the examples")
