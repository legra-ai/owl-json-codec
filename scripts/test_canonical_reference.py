"""Compare the reference implementation of the canonical form with other methods.

1. Random documents: two have the same canonical form exactly when an exhaustive search
   over all numberings finds the same ontology.
2. All graphs and hypergraphs up to a few individuals: the number of canonical forms is
   the number of graphs up to a renaming, which Burnside's lemma gives independently.
3. The view of a line tells the same apart as the whole text with one individual marked.
4. Pairs of networks that are known to be hard to tell apart.
"""
import itertools
import json
import math
import random

from canonical_reference import (
    Labelling, canonical, jcs, labels_in, parse, render, substitute)
from canonical_vectors import relabelled

HEADER = {"owlJson": "1", "extensions": ["graph"]}


def document(lines):
    return "".join(json.dumps(line) + "\n" for line in [HEADER, *lines])


def exhaustive(text):
    """A canonical form by brute force: the least text over all numberings.

    Numberings that contradict the order of the first-degree hashes are left out.
    """
    header, axioms = parse(text)
    first = Labelling([header, *axioms]).first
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
    return document(lines)


def random_documents(rounds=1500):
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


def different(*names):
    return {"DifferentIndividuals": [f"_:x{name}" for name in names]}


def related(x, y):
    return {"ObjectPropertyAssertion": ["<e:p>", f"_:x{x}", f"_:x{y}"]}


def one_of(names):
    return {"ObjectOneOf": [f"_:x{name}" for name in names]}


def separate(size, make):
    """Every individual is mentioned, and each edge is an axiom."""
    everyone = [{"ClassAssertion": ["<e:C>", f"_:x{x}"]} for x in range(size)]
    return lambda edges: everyone + [make(*edge) for edge in edges]


def nested(size):
    """One axiom holds everything, with each edge as a set inside a set."""
    return lambda edges: [{"DisjointClasses": ["<e:C>", one_of(range(size)),
                                              *map(one_of, edges)]}]


def burnside(size, edges, ordered):
    """The number of sets of edges up to a renaming of the individuals."""
    fixed = 0
    for renaming in itertools.permutations(range(size)):
        left, cycles = set(edges), 0
        while left:
            edge, cycles = next(iter(left)), cycles + 1
            while edge in left:
                left.remove(edge)
                edge = tuple(renaming[x] for x in edge)
                edge = edge if ordered else tuple(sorted(edge))
        fixed += 2 ** cycles
    return fixed // math.factorial(size)


def subsets(size, counts):
    return [edge for count in counts for edge in itertools.combinations(range(size), count)]


def small_graphs():
    for name, size, edges, ordered, make in (
        ("graphs", 3, subsets(3, [2]), False, separate(3, different)),
        ("graphs", 4, subsets(4, [2]), False, separate(4, different)),
        ("graphs", 5, subsets(5, [2]), False, separate(5, different)),
        ("directed graphs with loops", 3, list(itertools.product(range(3), repeat=2)), True,
         separate(3, related)),
        ("directed graphs", 4, list(itertools.permutations(range(4), 2)), True,
         separate(4, related)),
        ("hypergraphs", 4, subsets(4, [2, 3, 4]), False, separate(4, different)),
        ("hypergraphs of triples", 5, subsets(5, [3]), False, separate(5, different)),
        ("hypergraphs in one axiom", 4, subsets(4, [1, 2, 3]), False, nested(4)),
        ("graphs in one axiom", 5, subsets(5, [2]), False, nested(5)),
    ):
        forms = {canonical(document(make([edge for i, edge in enumerate(edges) if chosen >> i & 1])))
                 for chosen in range(2 ** len(edges))}
        expected = burnside(size, edges, ordered)
        assert len(forms) == expected, f"{name} of {size}: {len(forms)}, not {expected}"
        print(f"{name} of {size}: {2 ** len(edges)} documents, {expected} canonical forms")


def views():
    """The view of an individual and the text that marks it determine each other."""
    documents = [random_document(random.Random(seed)) for seed in range(3000)]
    sets = subsets(4, [1, 2, 3])
    documents += [document(nested(4)([edge for i, edge in enumerate(sets) if chosen >> i & 1]))
                  for chosen in range(0, 2 ** len(sets), 3)]
    texts, views = {}, {}
    for text in documents:
        header, axioms = parse(text)
        for line in [header, *axioms]:
            for x, view in Labelling.views(line, {}).items():
                marked = jcs(substitute(line, lambda y: "_:a" if y == x else "_:z"))
                assert texts.setdefault(view, marked) == marked, f"one view for two:\n{text}"
                assert views.setdefault(marked, view) == view, f"two views for one:\n{text}"
    print(f"{len(views)} different views")


def pairs():
    """Two different networks each, with the same number of lines at every individual."""
    def ring(size, *steps):
        return [(x, (x + step) % size) for x in range(size) for step in steps]

    def prism(size):
        return ring(size, 1) + [(size + x, size + y) for x, y in ring(size, 1)] + [
            (x, size + x) for x in range(size)]

    def moebius(size):
        return ring(2 * size, 1) + [(x, x + size) for x in range(size)]

    def ways(turned):
        """Four paths between two individuals, of which two may run the other way."""
        found = [("u", "v"), ("v", "u")]
        for i in range(4):
            ends = "vu" if turned and i % 2 else "uv"
            found += [(ends[0], f"a{i}"), (f"a{i}", ends[1])]
        return [related(x, y) for x, y in found]

    def undirected(edges):
        return [different(*edge) for edge in edges]

    fano = [(0, 1, 2), (0, 3, 4), (0, 5, 6), (1, 3, 5), (1, 4, 6), (2, 3, 6), (2, 4, 5)]
    return {
        "one ring or two": (undirected(ring(6, 1)),
                            undirected(ring(3, 1) + [(x + 3, y + 3) for x, y in ring(3, 1)])),
        "K3,3 and a prism": (undirected(moebius(3)), undirected(prism(3))),
        "a prism and a Moebius ladder of 5": (undirected(prism(5)), undirected(moebius(5))),
        "a prism and a Moebius ladder of 7": (undirected(prism(7)), undirected(moebius(7))),
        "rings of 13 with chords": (undirected(ring(13, 1, 5)), undirected(ring(13, 1, 2))),
        "the Fano plane with one line changed": (undirected(fano),
                                                 undirected([*fano[:-1], (2, 4, 6)])),
        "paths that are turned": (ways(False), ways(True)),
    }


def hard_pairs():
    for name, both in pairs().items():
        forms = []
        for lines in both:
            text = document(lines)
            found = {canonical(relabelled(text, seed), tries=20_000) for seed in range(3)}
            assert len(found) == 1, f"{name}: labels matter"
            forms += found
        assert forms[0] != forms[1], f"{name}: one form for two"
        print(f"two canonical forms: {name}")


if __name__ == "__main__":
    random_documents()
    small_graphs()
    views()
    hard_pairs()
