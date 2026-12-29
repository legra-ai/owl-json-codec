"""Reference implementation of the OWL/JSON canonical form (spec/06-canonical.md).

It follows the text of the specification step by step, without any shortcut, and
shares no code with the Rust codec. It expects a valid document. It does not skip
interchangeable individuals, so tangled ones can cost a factorial number of tries.

    canonical_reference.py FILE

prints the canonical form of FILE. canonical_vectors.py checks and writes the test
vectors, and test_canonical_reference.py compares the results with other methods.
"""
import hashlib
import itertools
import json
import math
import re
import sys
from collections import Counter
from pathlib import Path

# Production Language-Tag of RFC 5646, section 2.1. The regular grandfathered tags
# match langtag. No variant and no singleton may occur twice (2.2.5 and 2.2.6).
LANGTAG = re.compile(
    "(?:[a-z]{2,3}(?:-[a-z]{3}){0,3}|[a-z]{4,8})(?:-[a-z]{4})?(?:-(?:[a-z]{2}|[0-9]{3}))?"
    "(?P<variants>(?:-(?:[a-z0-9]{5,8}|[0-9][a-z0-9]{3}))*)"
    "(?P<extensions>(?:-[0-9a-wy-z](?:-[a-z0-9]{2,8})+)*)(?:-x(?:-[a-z0-9]{1,8})+)?")
PRIVATE_USE = re.compile("x(?:-[a-z0-9]{1,8})+")
IRREGULAR = set(
    "en-gb-oed i-ami i-bnn i-default i-enochian i-hak i-klingon i-lux i-mingo i-navajo i-pwn "
    "i-tao i-tay i-tsu sgn-be-fr sgn-be-nl sgn-ch-de".split())
RDF = "http://www.w3.org/1999/02/22-rdf-syntax-ns#"
XSD = "http://www.w3.org/2001/XMLSchema#"
RDFS = "http://www.w3.org/2000/01/rdf-schema#"
OWL = "http://www.w3.org/2002/07/owl#"
STANDARD = {"rdf": RDF, "rdfs": RDFS, "xsd": XSD, "owl": OWL}
# Construct -> the smallest number of elements of its one set of arguments.
SETS = {name: 2 for name in (
    "EquivalentClasses DisjointClasses ObjectIntersectionOf ObjectUnionOf "
    "EquivalentObjectProperties DisjointObjectProperties InverseObjectProperties "
    "EquivalentDataProperties DisjointDataProperties SameIndividual DifferentIndividuals "
    "DataIntersectionOf DataUnionOf").split()} | {"ObjectOneOf": 1, "DataOneOf": 1}
CARDINALITIES = {f"{kind}{bound}Cardinality": filler
                 for kind, filler in (("Object", f"<{OWL}Thing>"), ("Data", f"<{RDFS}Literal>"))
                 for bound in ("Min", "Max", "Exact")}


class WorkLimit(Exception):
    """Error E23: more tries than this program is willing to make."""


def jcs(value):
    """RFC 8785 for OWL/JSON: only strings, and member names are ASCII."""
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=True)


def is_label(text):
    return text.startswith("_:")


def is_language_tag(tag):
    """Whether tag is a language tag as spec/03-terms.md defines it."""
    if not tag.isascii():
        return False
    tag = tag.lower()
    found = LANGTAG.fullmatch(tag)
    if not found:
        return tag in IRREGULAR or PRIVATE_USE.fullmatch(tag) is not None
    variants = found["variants"].split("-")[1:]
    singletons = re.findall("-([a-z0-9])(?=-)", found["extensions"])
    return all(len(set(parts)) == len(parts) for parts in (variants, singletons))


def as_set(items, minimum, distinct=True):
    """Rule 4: sort by canonical JSON, remove duplicates, keep the minimum."""
    ordered = sorted(items, key=lambda item: jcs(item).encode())
    if distinct:
        ordered = [item for item, _ in itertools.groupby(ordered)]
    return ordered[:1] * (minimum - len(ordered)) + ordered


def with_sets(construct, value, distinct):
    """Order the sets among the arguments of a construct."""
    if construct in SETS:
        return as_set(value, SETS[construct], distinct)
    if construct == "DisjointUnion":
        return value[:1] + as_set(value[1:], 2, distinct)
    if construct == "HasKey":
        return [value[0], as_set(value[1], 0, distinct), as_set(value[2], 0, distinct)]
    if construct == "DatatypeRestriction":
        pairs = [list(pair) for pair in zip(value[1::2], value[2::2])]
        return value[:1] + [item for pair in as_set(pairs, 1, distinct) for item in pair]
    if construct == "annotations":
        return as_set(value, 1, distinct)
    return value


class Reader:
    """Rules 1 to 4 and 8, with the labels as they are written."""

    def __init__(self, prefixes):
        self.prefixes = {**STANDARD, **prefixes}

    def reference(self, text):
        if text.startswith("<") or is_label(text):
            return text
        prefix, local = text.split(":", 1)
        return f"<{self.prefixes[prefix]}{local}>"

    def literal(self, items):
        lexical, *rest = items
        if not rest:
            return [lexical]
        if rest[0].startswith("@"):
            return [lexical, rest[0].lower(), *rest[1:]]
        datatype = self.reference(rest[0])
        if datatype == f"<{XSD}string>":
            return [lexical]
        if datatype == f"<{RDF}PlainLiteral>":
            text, at, tag = lexical.rpartition("@")
            if at and not tag:
                return [text]
            if at and is_language_tag(tag):
                return [text, f"@{tag.lower()}"]
            return [lexical]
        return [lexical, datatype]

    def value(self, construct, value):
        if construct == "Literal":
            return self.literal(value)
        if isinstance(value, dict):
            return self.construct(value)
        if isinstance(value, str):
            return self.reference(value)
        if construct in CARDINALITIES:
            number, *rest = value
            rest = [self.value(None, item) for item in rest]
            if rest[1:] == [CARDINALITIES[construct]]:
                rest.pop()
            return [number, *rest]
        return with_sets(construct, [self.value(None, item) for item in value], True)

    def construct(self, node):
        return {name: self.value(name, value) for name, value in node.items()}

    def header(self, node):
        found = {"owlJson": node["owlJson"]}
        for name in ("ontology", "version"):
            if name in node:
                found[name] = self.reference(node[name])
        if "extensions" in node:
            found["extensions"] = sorted(node["extensions"])
        if "imports" in node:
            entries = [entry if isinstance(entry, str) else entry[0] for entry in node["imports"]]
            found["imports"] = as_set([self.reference(entry) for entry in entries], 1)
        if "annotations" in node:
            found["annotations"] = self.value("annotations", node["annotations"])
        return found


def labels_in(node):
    return set(occurrences(node))


def substitute(node, token, construct=None):
    """Replace every label by its token and order the sets again. Nothing is removed."""
    if isinstance(node, dict):
        return {name: substitute(value, token, name) for name, value in node.items()}
    if isinstance(node, list):
        if construct == "Literal":
            return node
        return with_sets(construct, [substitute(item, token) for item in node], False)
    return token(node) if is_label(node) else node


class Token(str):
    """A token that remembers its label."""

    def __new__(cls, text, label):
        token = super().__new__(cls, text)
        token.label = label
        return token


def in_order(node):
    """The labels behind the tokens, in the order of the canonical JSON."""
    if isinstance(node, dict):
        return [x for name in sorted(node) for x in in_order(node[name])]
    if isinstance(node, list):
        return [x for item in node for x in in_order(item)]
    return [node.label] if isinstance(node, Token) else []


def in_set(construct, index):
    """Whether the argument with this index is an element of a set."""
    return construct in SETS or construct == "annotations" or (
        construct == "DisjointUnion" and index > 0)


def positions(node, construct=None):
    """The number of tokens in node, and the positions of every label among them.

    Equal elements of a set can stand in any order. For each label on its own, they
    are put in the order that gives it the least list of positions.
    """
    if isinstance(node, Token):
        return 1, {node.label: [0]}
    if isinstance(node, dict):
        runs = [[positions(node[name], name)] for name in sorted(node)]
    elif isinstance(node, list) and construct != "Literal":
        equal = itertools.groupby(enumerate(node), key=lambda entry: (
            jcs(entry[1]) if in_set(construct, entry[0]) else entry[0]))
        runs = [[positions(item) for _, item in run] for _, run in equal]
    else:
        runs = []
    total, found = 0, {}
    for run in runs:
        size = run[0][0]
        near = {}
        for _, inside in run:
            for label, places in inside.items():
                # The end counts as greater than any position, so {0, 1} is before {0}.
                near.setdefault(label, []).append([*places, math.inf])
        for label, elements in near.items():
            for index, places in enumerate(sorted(elements)):
                start = total + index * size
                found.setdefault(label, []).extend(start + place for place in places[:-1])
        total += size * len(run)
    return total, found


def digest(lines):
    return hashlib.sha256("".join(f"{line}\n" for line in lines).encode()).hexdigest()


def by_bytes(lines):
    return sorted(lines, key=str.encode)


class Labelling:
    """Canonical labels for the anonymous individuals of a list of lines."""

    def __init__(self, lines, tries=None):
        self.tries = tries  # how many more individuals may be tried; None is no limit
        self.mentions = {}
        for line in lines:
            for label in labels_in(line):
                self.mentions.setdefault(label, []).append(line)
        self.occurrences = {id(line): Counter(occurrences(line)) for line in lines}
        self.canonical = {}
        self.first = self.first_degree(lines)
        self.label_unique()
        self.label_tied(lines)

    @staticmethod
    def views(line, tokens):
        """How each individual without a token sees the line."""
        skeleton = substitute(line, lambda y: Token(tokens.get(y, "_:z"), y))
        whole = digest([jcs(skeleton)])
        _, found = positions(skeleton)
        return {x: " ".join([whole, *map(str, places)])
                for x, places in found.items() if x not in tokens}

    def first_degree(self, lines):
        seen = {x: [] for x in self.mentions}
        for line in lines:
            for x, view in self.views(line, {}).items():
                seen[x].append(view)
        return {x: digest(by_bytes(views)) for x, views in seen.items()}

    def label(self, x):
        self.canonical[x] = f"_:b{len(self.canonical)}"

    def label_unique(self):
        ordered = sorted(self.mentions, key=self.first.get)
        for _, group in itertools.groupby(ordered, key=self.first.get):
            group = list(group)
            if len(group) == 1:
                self.label(group[0])

    def label_tied(self, lines):
        tied = self.mentions.keys() - self.canonical.keys()
        empty = {x: [] for x in tied}
        results = [self.part(members, inside, empty, self.canonical, {}, 0)
                   for members, inside in parts(tied, lines)]
        for _, order in sorted(results, key=lambda result: result[0]):
            for x in order:
                self.label(x)

    def part(self, members, lines, notes, tokens, folded, depth):
        """The hash of a part, and the order of its individuals.

        A note is a string with the individuals that it accounts for, in order.
        For every folded individual, folded has its hash and order.
        """
        members, tokens = set(members), dict(tokens)
        notes = {x: list(notes[x]) for x in members}
        folded = dict(folded)

        def note(line, x=None):
            """The digest of the text, and the individuals that were folded into it."""
            text = substitute(line, lambda y: Token("_:a" if y == x else tokens[y], y))
            inside = [z for y in in_order(text) if y in folded for z in folded[y][1]]
            return digest([jcs(text)]), inside

        while True:
            lines, before = [], lines
            for line in before:
                near = self.occurrences[id(line)].keys() & members
                if not near:
                    return note(line)
                if len(near) == 1:
                    x, = near
                    notes[x].append(note(line, x))
                else:
                    lines.append(line)
            if len(members) == 1:
                x, = members
                return summary(x, notes[x])

            ends = {x for x in members if self.is_end(x, lines)}
            for x in ends:
                folded[x] = summary(x, notes[x])
                tokens[x] = f"_:h{folded[x][0]}"
            if ends:
                members -= ends
                continue

            hanging = leaves(members, lines)
            for y, leaf, near in hanging:
                found, order = self.part(leaf, near, notes, {**tokens, y: f"_:p{depth}"},
                                         folded, depth + 1)
                notes[y].append((f"+{found}", order))
                members -= leaf
                lines = [line for line in lines if line not in near]
            if hanging:
                continue

            looks = {}
            seen = {x: [string for string, _ in notes[x]] for x in members}
            for line in lines:
                for x, view in self.views(line, tokens).items():
                    seen[x].append(view)
            for x, strings in seen.items():
                looks.setdefault(digest(by_bytes(strings)), []).append(x)
            _, _, candidates = min((len(group), look, group) for look, group in looks.items())
            return min((self.fixed(x, members, lines, notes, tokens, folded, depth)
                        for x in candidates),
                       key=lambda result: result[0])

    def fixed(self, x, members, lines, notes, tokens, folded, depth):
        """The hash and order of a part when x is fixed."""
        if self.tries is not None:
            self.tries -= 1
            if self.tries < 0:
                raise WorkLimit
        found = list(notes[x])
        for rest, inside in parts(members - {x}, lines):
            result, order = self.part(rest, inside, notes, {**tokens, x: f"_:p{depth}"},
                                      folded, depth + 1)
            found.append((f"+{result}", order))
        return summary(x, found)

    def is_end(self, x, lines):
        near = [found[x] for line in lines if x in (found := self.occurrences[id(line)])]
        return near == [1]


def occurrences(node, construct=None):
    """The label at every place, in any order."""
    if isinstance(node, dict):
        return [x for name, value in node.items() for x in occurrences(value, name)]
    if isinstance(node, list):
        return [] if construct == "Literal" else [x for item in node for x in occurrences(item)]
    return [node] if is_label(node) else []


def summary(x, notes):
    """The hash of an individual with everything that its notes account for."""
    notes = sorted(notes, key=lambda note: note[0].encode())
    return digest(string for string, _ in notes), [x, *(y for _, order in notes for y in order)]


def parts(members, lines):
    """Divide members by the lines that connect them. Each part has its lines."""
    left = set(members)
    near = [(line, labels_in(line) & left) for line in lines]
    while left:
        part, todo = set(), {next(iter(left))}
        while todo:
            part |= todo
            todo = {y for _, found in near if found & todo for y in found} - part
        left -= part
        yield part, [line for line, found in near if found & part]


def leaves(members, lines):
    """The leaf parts with their cut individuals; only the single ones if there are any."""
    divided = {y: list(parts(members - {y}, lines)) for y in members}
    cuts = {y for y, found in divided.items() if len(found) > 1}
    found = [(y, part, near) for y in cuts for part, near in divided[y] if not part & cuts]
    return [leaf for leaf in found if len(leaf[1]) == 1] or found


def parse(text):
    """The header and the axioms after rules 1 to 4, without duplicates."""
    header, *axioms = [json.loads(line) for line in text.rstrip("\n").split("\n")]
    reader = Reader(header.get("prefixes", {}))
    distinct = {jcs(line): line for line in map(reader.construct, axioms)}
    return reader.header(header), list(distinct.values())


def render(header, axioms, names):
    lines = [jcs(substitute(line, names.__getitem__)) for line in axioms]
    return "".join(f"{line}\n" for line in
                   [jcs(substitute(header, names.__getitem__)), *by_bytes(lines)])


def canonical(text, tries=None):
    header, axioms = parse(text)
    return render(header, axioms, Labelling([header, *axioms], tries).canonical)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.stdout.write(canonical(Path(sys.argv[1]).read_text(encoding="utf-8")))
