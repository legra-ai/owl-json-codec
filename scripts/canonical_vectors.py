"""The test vectors of the canonical form (spec/06-canonical.md).

    canonical_vectors.py --check    compare the reference implementation with every vector
    canonical_vectors.py --write    write the expected bytes in examples/canonical
"""
import hashlib
import json
import random
import sys
from pathlib import Path

from canonical_reference import SETS, WorkLimit, canonical, labels_in

VECTORS = Path(__file__).resolve().parents[1] / "examples/canonical"
SUFFIX = ".canonical.owjl"
# Its number of tries is out of reach on purpose, so no bytes can be given.
POISON = "poison.owjl"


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


def contacts(count, cities):
    """One person with contacts, whose addresses are in one of the cities."""
    lines = ['{"owlJson":"1","prefixes":{"":"http://example.org/family#"}}']
    for i in range(count):
        lines += [f'{{"ObjectPropertyAssertion":[":knows","_:ann","_:c{i}"]}}',
                  f'{{"ObjectPropertyAssertion":[":address","_:c{i}","_:a{i}"]}}',
                  f'{{"DataPropertyAssertion":[":city","_:a{i}",'
                  f'{{"Literal":["City {i % cities}"]}}]}}']
    return "".join(f"{line}\n" for line in lines)


def crowd(count, numbered):
    """One axiom with many individuals, which are all alike unless they are numbered."""
    members = ",".join(f'"_:m{i}"' for i in range(count))
    lines = ['{"owlJson":"1","prefixes":{"":"http://example.org/family#"}}',
             f'{{"DifferentIndividuals":[{members}]}}']
    if numbered:
        lines += [f'{{"DataPropertyAssertion":[":number","_:m{i}",{{"Literal":["{i}"]}}]}}'
                  for i in range(count)]
    return "".join(f"{line}\n" for line in lines)


# Documents that are too long to show -> SHA-256 of the canonical form. The
# specification lists the same values.
LONG = {
    "1,000 contacts, 1 city": (
        contacts(1000, 1),
        "7e617d80cade31460bdb128a6e48243c12124c21c8ee394fc9be2e4918ad8b02"),
    "1,000 contacts, 3 cities": (
        contacts(1000, 3),
        "0602deca3f5e17a2a03ce23edd70374de7d92e532a53ea31778cc5b714398542"),
    "8,000 in one axiom, alike": (
        crowd(8000, False),
        "a25009b29b4dd92dc3e145ace6ea711352dc34cfaf46540bf2ca67697ed7078b"),
    "8,000 in one axiom, numbered": (
        crowd(8000, True),
        "61d1bf903485fe8f4b168f15750a2f4f4cf21a26e43542ec697edbb110d4b73b"),
}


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
    for name, (text, expected) in LONG.items():
        for given in (text, relabelled(text, 1)):
            found = hashlib.sha256(canonical(given).encode()).hexdigest()
            if found != expected:
                sys.exit(f"{name}: {found}, expected {expected}")
        print("canonical", name)


def write():
    for path in vectors():
        if path.name != POISON:
            found = canonical(path.read_text(encoding="utf-8"))
            path.with_name(path.stem + SUFFIX).write_text(found, encoding="utf-8")


if __name__ == "__main__":
    commands = {"--check": check, "--write": write}
    if len(sys.argv) != 2 or sys.argv[1] not in commands:
        sys.exit(__doc__)
    commands[sys.argv[1]]()
