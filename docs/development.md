---
title: Building and checking
nav_order: 4
---

# Building and checking

## Where things are

| Path | Holds | Published as |
| --- | --- | --- |
| `spec/` | the specification, one Markdown file per section | [OWL/JSON specification](https://legra-ai.github.io/owl-json-codec/spec/owl-json/) |
| `publication/` | the GraphArch publication definitions of the specification and of this site | the structure of both |
| `schema/` | JSON Schema 2020-12 for the header line, the axiom line and the pretty form | [Schemas](https://legra-ai.github.io/owl-json-codec/data/schemas/) |
| `examples/` | valid documents | [Examples](examples.md) |
| `examples/canonical/` | documents with their canonical forms | [Canonical examples](canonical-examples.md) |
| `examples/invalid/` | documents a reader must reject | [Invalid examples](invalid-examples.md) |
| `docs/` | these pages | Documentation |
| `src/` | the Rust crate | [Code](https://legra-ai.github.io/owl-json-codec/code/) |

## The site

The GraphArch workflow builds this site and the specification from one commit
and publishes them to GitHub Pages on every push to `main`. To build it
locally, install [GraphArch](https://ekgf.github.io/grapharch/) and run:

```sh
grapharch build --offline --output target/grapharch -- .
```

`.grapharch/grapharch.ttl` names the publication definitions and keeps the
specification sources and the example files out of the published pages and
datasets.

## Checks

CI runs six scripts besides the Rust checks:

- `scripts/test_spec_artifacts.py` validates every example against the
  schemas. It checks that every invalid example is rejected, that JCS order
  puts the construct key first, and that the pretty Primer document is
  equivalent to its line form. It needs `jsonschema` 4.18 or later.
- `scripts/canonical_vectors.py --check` compares every test vector of the canonical
  form with `scripts/canonical_reference.py`, which computes it as the
  specification describes, independently of the Rust crate. `--write` generates the
  expected bytes.
- `scripts/test_canonical_reference.py` compares that script with an exhaustive
  search on random documents, counts the canonical forms of all small graphs, and
  tries pairs of networks that are hard to tell apart. It takes less than a minute.
- `scripts/test_documentation.py` checks that the documentation shows every
  example file and that no page links to a file of this repository on GitHub.
- `scripts/test_grapharch_pages.py` checks the GitHub Pages publication
  contract of the workflow.
- `scripts/test_package.py` runs the tests of the crate exactly as Cargo
  packages it.

```sh
python3 -m pip install --user 'jsonschema>=4.18,<5'
python3 scripts/test_spec_artifacts.py
python3 scripts/canonical_vectors.py --check
python3 scripts/test_canonical_reference.py
python3 scripts/test_documentation.py
python3 scripts/test_grapharch_pages.py
python3 scripts/test_package.py
```
