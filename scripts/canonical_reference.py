"""Reference implementation of the OWL/JSON canonical form (spec/06-canonical.md).

It follows the text of the specification step by step, without any shortcut, and
shares no code with the Rust codec. It expects a valid document. It does not skip
interchangeable individuals, so tangled ones can cost a factorial number of tries.

    canonical_reference.py FILE            print the canonical form of FILE
    canonical_reference.py --check         compare every test vector
    canonical_reference.py --write         write the expected bytes of the vectors
    canonical_reference.py --self-test     compare with exhaustive search
"""
import hashlib
import itertools
import json
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VECTORS = ROOT / "examples/canonical"
SUFFIX = ".canonical.owjl"
# Its number of tries is out of reach on purpose, so no bytes can be given.
POISON = "poison.owjl"
# The number of contacts and cities -> SHA-256 of the canonical form. The specification
# lists the same values. The documents are too long to show.
CONTACTS = {
    (1000, 1): "7e617d80cade31460bdb128a6e48243c12124c21c8ee394fc9be2e4918ad8b02",
    (1000, 3): "29020cad98e6d7521b550f3e20a2aeaa5085dc5f961ad7d2b4d570bd2d87e8b3",
}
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
        if datatype == f"<{RDF}PlainLiteral>" and "@" in lexical:
            text, tag = lexical.rsplit("@", 1)
            return [text, f"@{tag.lower()}"] if tag else [text]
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


def labels_in(node, construct=None):
    if isinstance(node, dict):
        return {x for name, value in node.items() for x in labels_in(value, name)}
    if isinstance(node, list):
        return set() if construct == "Literal" else {x for item in node for x in labels_in(item)}
    return {node} if is_label(node) else set()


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
        self.canonical = {}
        self.first = {x: self.first_degree(x) for x in self.mentions}
        self.label_unique()
        self.label_tied(lines)

    def first_degree(self, x):
        return digest(by_bytes(
            jcs(substitute(line, lambda y: "_:a" if y == x else "_:z"))
            for line in self.mentions[x]))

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

        def replaced(line, x=None, other=None):
            return substitute(
                line, lambda y: Token("_:a" if y == x else tokens.get(y, other), y))

        def text(line, x=None, other=None):
            return jcs(replaced(line, x, other))

        def inside(line, x=None):
            """The folded individuals in the order of the text, each with its own."""
            return [z for y in in_order(replaced(line, x)) if y in folded for z in folded[y][1]]

        while True:
            lines, before = [], lines
            for line in before:
                near = labels_in(line) & members
                if not near:
                    return digest([text(line)]), inside(line)
                if len(near) == 1:
                    x, = near
                    notes[x].append((text(line, x), inside(line, x)))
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
            for x in members:
                look = [string for string, _ in notes[x]]
                look += [text(line, x, "_:z") for line in lines if x in labels_in(line)]
                looks.setdefault(digest(by_bytes(look)), []).append(x)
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

    @staticmethod
    def is_end(x, lines):
        near = [line for line in lines if x in labels_in(line)]
        return len(near) == 1 and occurrences(near[0], x) == 1


def occurrences(node, x, construct=None):
    if isinstance(node, dict):
        return sum(occurrences(value, x, name) for name, value in node.items())
    if isinstance(node, list):
        return 0 if construct == "Literal" else sum(occurrences(item, x) for item in node)
    return int(node == x)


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


def relabelled(text, seed):
    """The same ontology with other labels and another order of lines."""
    choice = random.Random(seed)
    header, *axioms = [json.loads(line) for line in text.rstrip("\n").split("\n")]
    old = sorted({x for line in [header, *axioms] for x in labels_in(line)})
    new = [f"_:n{i}" for i in range(len(old))]
    choice.shuffle(new)
    names = dict(zip(old, new))

    def rename(node, construct=None):
        if isinstance(node, dict):
            return {name: rename(value, name) for name, value in node.items()}
        if isinstance(node, list):
            if construct == "Literal":
                return node
            items = [rename(item) for item in node]
            if construct in SETS or construct == "annotations":
                choice.shuffle(items)
            return items
        return names.get(node, node)

    lines = [rename(line) for line in axioms]
    choice.shuffle(lines)
    return "".join(json.dumps(line) + "\n" for line in [rename(header), *lines])


def exhaustive(text):
    """A canonical form by brute force: the least text over all numberings.

    Numberings that contradict the order of the first-degree hashes are left out.
    """
    header, axioms = parse(text)
    first = Labelling([header, *axioms], tries=None).first
    ordered = sorted(first, key=first.get)
    groups = [list(group) for _, group in itertools.groupby(ordered, key=first.get)]
    orders = itertools.product(*map(itertools.permutations, groups))
    return min(render(header, axioms, {x: f"_:b{i}" for i, x in
                                       enumerate(itertools.chain(*order))})
               for order in orders)


def random_document(choice):
    names = [f"_:x{i}" for i in range(choice.randint(2, 5))]

    def pick(count):
        return [choice.choice(names) for _ in range(count)]

    def annotation(depth):
        node = {"Annotation": ["<e:q>", *pick(1)]}
        if depth and choice.random() < 0.5:
            node["annotations"] = [annotation(depth - 1) for _ in range(choice.randint(1, 2))]
        return node

    def axiom():
        node = choice.choice([
            lambda: {"ObjectPropertyAssertion": ["<e:p>", *pick(2)]},
            lambda: {"ObjectPropertyAssertion": ["<e:p>", *pick(2)]},
            lambda: {"DifferentIndividuals": pick(3)},
            lambda: {"ClassAssertion": [{"ObjectOneOf": pick(2)}, *pick(1)]},
            lambda: {"SubClassOf": [{"ObjectUnionOf": [{"ObjectOneOf": pick(2)},
                                                       {"ObjectOneOf": pick(2)}]}, "<e:C>"]},
        ])()
        if choice.random() < 0.2:
            node["annotations"] = [annotation(1)]
        if choice.random() < 0.2:
            node["graph"] = "<e:g>"
        return node

    header = {"owlJson": "1", "extensions": ["graph"]}
    if choice.random() < 0.2:
        header["annotations"] = [annotation(1)]
    lines = [header, *(axiom() for _ in range(choice.randint(1, 6)))]
    return "".join(json.dumps(line) + "\n" for line in lines)


def shape(choice):
    """Pairs of individuals that form a tree, a star, a ring or a mix of them."""
    size = choice.randint(3, 6)
    ring = [(i, (i + 1) % size) for i in range(size)]
    tree = [(choice.randrange(i), i) for i in range(1, size)]
    star = [(0, i) for i in range(1, size)]

    def beside(pairs, count):
        return pairs + [(x + count, y + count) for x, y in pairs]

    return choice.choice([
        lambda: tree,
        lambda: [pair if choice.random() < 0.7 else pair[::-1] for pair in tree],
        lambda: star,
        lambda: ring,
        # Nested stars: every member of a star has a star of its own.
        lambda: [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)],
        # Shared neighbours: two centres with the same members.
        lambda: [(x, y) for x in (0, 1) for y in range(2, size)],
        # Disconnected twins, and a forest whose trees can differ.
        lambda: beside([(0, 1), (choice.choice([0, 1]), 2)], 3),
        lambda: beside([(0, 1), (0, 2)], 3) + [(6, 7)],
        lambda: [(0, 1), (choice.choice([0, 1]), 2), (3, 4), (choice.choice([3, 4]), 5)],
        lambda: beside([(0, 1), (1, 2), (2, 0)], 3),
        # Rings with trees, and rings that share an individual or a line.
        lambda: ring[:3] + [(2, 0)] + [(choice.randrange(i), i) for i in range(3, 7)],
        lambda: [(0, 1), (1, 2), (2, 0), (0, 3), (3, 4), (4, 0)],
        lambda: [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (0, 3)],
        lambda: [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5), (4, 6), (5, 6)],
    ])()


def shaped_document(choice):
    """A shape in the form of axioms, with a few details that break its symmetry."""
    lines = []
    for x, y in shape(choice):
        x, y = f"_:x{x}", f"_:x{y}"
        lines.append(choice.choice([
            {"ObjectPropertyAssertion": ["<e:p>", x, y]},
        ] * 12 + [
            {"ObjectPropertyAssertion": ["<e:p>", y, x]},
            {"DifferentIndividuals": [x, y]},
            {"ObjectPropertyAssertion": ["<e:p>", x, y], "graph": "<e:g>"},
            {"ObjectPropertyAssertion": ["<e:p>", x, y],
             "annotations": [{"Annotation": ["<e:q>", choice.choice([x, y])]}]},
        ]))
    names = sorted({x for line in lines for x in labels_in(line)})
    if choice.random() < 0.4:
        lines += [{"ObjectPropertyAssertion": ["<e:r>", *line["ObjectPropertyAssertion"][1:]]}
                  for line in lines if "ObjectPropertyAssertion" in line]
    if choice.random() < 0.3:
        lines += [{"ObjectPropertyAssertion": ["<e:p>", "<e:named>", x]} for x in names]
    if choice.random() < 0.3:
        lines.append({"DifferentIndividuals": choice.sample(names, choice.randint(3, len(names)))
                      if len(names) > 3 else names * 2})
    if choice.random() < 0.3:
        lines.append({"ClassAssertion": ["<e:C>", choice.choice(names)]})
    if choice.random() < 0.15:
        # One axiom that holds a whole shape in nested sets.
        pairs = [{"ObjectOneOf": [f"_:x{x}", f"_:x{y}"]} for x, y in shape(choice)]
        lines = [{"DisjointClasses": [*pairs, "<e:C>"]}]
    header = {"owlJson": "1", "extensions": ["graph"]}
    return "".join(json.dumps(line) + "\n" for line in [header, *lines])


def self_test(rounds=1500):
    """Equal bytes exactly when exhaustive search finds the same ontology."""
    for kind in (random_document, shaped_document):
        forms = {}
        for seed in range(rounds):
            text = kind(random.Random(seed))
            found = canonical(text)
            assert canonical(relabelled(text, seed)) == found, f"seed {seed}: labels matter\n{text}"
            assert canonical(found) == found, f"seed {seed}: not its own canonical form\n{text}"
            least = exhaustive(text)
            assert forms.setdefault(least, found) == found, f"seed {seed}: two forms\n{text}"
            assert exhaustive(found) == least, f"seed {seed}: another ontology\n{text}"
        assert len(set(forms.values())) == len(forms), "two ontologies share a form"
        print(f"{kind.__name__}: {rounds} documents, {len(forms)} different ontologies")


def contacts(count, cities):
    """One person with contacts, whose addresses are in one of the cities."""
    lines = ['{"owlJson":"1","prefixes":{"":"http://example.org/family#"}}']
    for i in range(count):
        lines += [f'{{"ObjectPropertyAssertion":[":knows","_:ann","_:c{i}"]}}',
                  f'{{"ObjectPropertyAssertion":[":address","_:c{i}","_:a{i}"]}}',
                  f'{{"DataPropertyAssertion":[":city","_:a{i}",'
                  f'{{"Literal":["City {i % cities}"]}}]}}']
    return "".join(f"{line}\n" for line in lines)


def vectors():
    return [path for path in sorted(VECTORS.glob("*.owjl")) if not path.name.endswith(SUFFIX)]


def check():
    for path in vectors():
        text = path.read_text(encoding="utf-8")
        if path.name == POISON:
            try:
                canonical(text, tries=20_000)
            except WorkLimit:
                print("E23      ", path.name)
                continue
            sys.exit(f"{path.name}: expected more tries than the limit")
        expected = path.with_name(path.stem + SUFFIX).read_text(encoding="utf-8")
        for seed in range(3):
            if canonical(relabelled(text, seed)) != expected:
                sys.exit(f"{path.name}: differs from its expected bytes")
        if canonical(text) != expected or canonical(expected) != expected:
            sys.exit(f"{path.name}: differs from its expected bytes")
        print("canonical", path.name)
    for (count, cities), expected in CONTACTS.items():
        text = contacts(count, cities)
        for given in (text, relabelled(text, 1)):
            found = hashlib.sha256(canonical(given).encode()).hexdigest()
            if found != expected:
                sys.exit(f"{count} contacts, {cities} cities: {found}, expected {expected}")
        print(f"canonical {count} contacts, {cities} cities")


def write():
    for path in vectors():
        if path.name != POISON:
            found = canonical(path.read_text(encoding="utf-8"))
            path.with_name(path.stem + SUFFIX).write_text(found, encoding="utf-8")


def main(arguments):
    commands = {"--check": check, "--write": write, "--self-test": self_test}
    if len(arguments) != 1:
        sys.exit(__doc__)
    if arguments[0] in commands:
        commands[arguments[0]]()
    else:
        sys.stdout.write(canonical(Path(arguments[0]).read_text(encoding="utf-8")))


if __name__ == "__main__":
    main(sys.argv[1:])
