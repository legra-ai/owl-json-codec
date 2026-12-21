"""Reference implementation of the OWL/JSON canonical form (spec/06-canonical.md).

It follows the text of the specification step by step, without any shortcut, and
shares no code with the Rust codec. It expects a valid document and is slow on
purpose: a group of n tied individuals costs up to n! paths.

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
# Its number of paths is out of reach on purpose, so no bytes can be given.
POISON = "poison.owjl"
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
    """Error E23: more paths than this program is willing to follow."""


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


def digest(lines):
    return hashlib.sha256("".join(f"{line}\n" for line in lines).encode()).hexdigest()


def by_bytes(lines):
    return sorted(lines, key=str.encode)


class Labelling:
    """Canonical labels for the anonymous individuals of a list of lines."""

    def __init__(self, lines, paths=None):
        self.paths = paths  # how many more paths may be followed; None is no limit
        self.mentions = {}
        for line in lines:
            for label in labels_in(line):
                self.mentions.setdefault(label, []).append(line)
        self.canonical = {}
        self.first = {x: self.first_degree(x) for x in self.mentions}
        self.label_unique()
        self.label_tied()

    def first_degree(self, x):
        return digest(by_bytes(
            jcs(substitute(line, lambda y: "_:a" if y == x else "_:z"))
            for line in self.mentions[x]))

    def label(self, x):
        self.canonical.setdefault(x, f"_:b{len(self.canonical)}")

    def label_unique(self):
        ordered = sorted(self.mentions, key=self.first.get)
        for _, group in itertools.groupby(ordered, key=self.first.get):
            group = list(group)
            if len(group) == 1:
                self.label(group[0])

    def clusters(self):
        left = {x for x in self.mentions if x not in self.canonical}
        while left:
            cluster, todo = set(), [left.pop()]
            while todo:
                x = todo.pop()
                cluster.add(x)
                near = {y for line in self.mentions[x] for y in labels_in(line)} & left
                left -= near
                todo += near
            yield cluster

    def label_tied(self):
        results = []
        for cluster in self.clusters():
            least = min(self.first[x] for x in cluster)
            results.append((least, *min(
                (self.neighbours(x, {x: "_:t0"}) for x in cluster if self.first[x] == least),
                key=lambda result: result[0])))
        for _, _, issued in sorted(results, key=lambda result: result[:2]):
            for x in issued:
                self.label(x)

    def neighbours(self, x, issued):
        """The neighbour hash of x, and the temporary labels after it."""
        def token(marked):
            def of(y):
                if y == x:
                    return "_:a"
                if y == marked:
                    return "_:y"
                return self.canonical.get(y) or issued.get(y) or f"_:h{self.first[y]}"
            return of

        data = by_bytes(jcs(substitute(line, token(None))) for line in self.mentions[x])
        groups = {}
        for y in {y for line in self.mentions[x] for y in labels_in(line)} - {x}:
            if y in self.canonical or y in issued:
                continue
            shared = [line for line in self.mentions[x] if y in labels_in(line)]
            related = digest([self.first[y], *by_bytes(
                jcs(substitute(line, token(y))) for line in shared)])
            groups.setdefault(related, []).append(y)
        for related in sorted(groups):
            path, issued = min(
                (self.path(order, issued) for order in itertools.permutations(groups[related])),
                key=lambda result: result[0])
            data += [related, path]
        return digest(data), issued

    def path(self, order, issued):
        if self.paths is not None:
            self.paths -= 1
            if self.paths < 0:
                raise WorkLimit
        issued = dict(issued)
        path, new = "", []
        for y in order:
            if y not in issued:
                issued[y] = f"_:t{len(issued)}"
                new.append(y)
            path += issued[y]
        for y in new:
            found, issued = self.neighbours(y, issued)
            path += f"{issued[y]}<{found}>"
        return path, issued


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


def canonical(text, paths=None):
    header, axioms = parse(text)
    return render(header, axioms, Labelling([header, *axioms], paths).canonical)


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
    """A canonical form by brute force: the least text over all numberings."""
    header, axioms = parse(text)
    old = sorted({x for line in [header, *axioms] for x in labels_in(line)})
    return min(render(header, axioms, dict(zip(old, (f"_:b{i}" for i in order))))
               for order in itertools.permutations(range(len(old))))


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


def self_test(rounds=1500):
    """Equal bytes exactly when exhaustive search finds the same ontology."""
    forms = {}
    for seed in range(rounds):
        text = random_document(random.Random(seed))
        found = canonical(text)
        assert canonical(relabelled(text, seed)) == found, f"seed {seed}: labels matter\n{text}"
        assert canonical(found) == found, f"seed {seed}: not its own canonical form\n{text}"
        least = exhaustive(text)
        assert forms.setdefault(least, found) == found, f"seed {seed}: two forms\n{text}"
        assert exhaustive(found) == least, f"seed {seed}: another ontology\n{text}"
    assert len(set(forms.values())) == len(forms), "two ontologies share a form"
    print(f"{rounds} random documents, {len(forms)} different ontologies")


def vectors():
    return [path for path in sorted(VECTORS.glob("*.owjl")) if not path.name.endswith(SUFFIX)]


def check():
    for path in vectors():
        text = path.read_text(encoding="utf-8")
        if path.name == POISON:
            try:
                canonical(text, paths=20_000)
            except WorkLimit:
                print("E23      ", path.name)
                continue
            sys.exit(f"{path.name}: expected more paths than the limit")
        expected = path.with_name(path.stem + SUFFIX).read_text(encoding="utf-8")
        for seed in range(3):
            if canonical(relabelled(text, seed)) != expected:
                sys.exit(f"{path.name}: differs from its expected bytes")
        if canonical(text) != expected or canonical(expected) != expected:
            sys.exit(f"{path.name}: differs from its expected bytes")
        print("canonical", path.name)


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
