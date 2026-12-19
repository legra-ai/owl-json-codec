"""Validate the OWL/JSON schemas and examples (valid and invalid) and pretty/line equivalence."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator as V
root = Path(__file__).resolve().parents[1]
S = {n: json.loads((root/f"schema/owl-json-{n}.schema.json").read_text()) for n in ("header","axiom","document")}
for s in S.values(): V.check_schema(s)
failures = []
H, A, D = (V(S[n]) for n in ("header","axiom","document"))
def check_lines(p):
    lines = p.read_text().split("\n")
    assert lines[-1] == "", "must end with LF"
    objs = [json.loads(l) for l in lines[:-1]]
    errs = [e.message for e in H.iter_errors(objs[0])]
    ext = "graph" in objs[0].get("extensions", [])
    for o in objs[1:]:
        errs += [e.message[:100] for e in A.iter_errors(o)]
        if "graph" in o and not ext: errs.append("graph without header extension")
    return objs, errs
for p in sorted((root/"examples").glob("*.owj")):
    if p.name.endswith(".pretty.owj"):
        doc = json.loads(p.read_text()); errs = [e.message for e in D.iter_errors(doc)]
        objs, _ = check_lines(root/"examples"/p.name.replace(".pretty",""))
        hdr = {k:v for k,v in doc.items() if k!="axioms"}
        assert [hdr]+doc["axioms"] == objs, "pretty != lines"
        assert list(doc)[-1] == "axioms"
    else:
        _, errs = check_lines(p)
    print("VALID  " if not errs else "INVALID", p.name, errs[:2])
    if errs: failures.append(p.name)
for p in sorted((root/"examples/invalid").glob("*.owj")):
    _, errs = check_lines(p)
    print("rejected" if errs else "ACCEPTED!", p.name, errs[:1])
    if not errs: failures.append(p.name)
if failures:
    sys.exit(f"failed: {failures}")
