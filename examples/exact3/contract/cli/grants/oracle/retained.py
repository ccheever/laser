"""Allow a compiler refresh to keep only unchanged, identified samples."""
import csv
import json
import os
from pathlib import Path

from audit_gate import before_audit
from group_runner import audit, evidence, oracle, repo, work
from samples import inputs


def mutations(modules):
    source = os.environ.get("CLI_GRANTS_PRIOR")
    prior = {}
    if source and not os.environ.get("CLI_FRESH_MUTATIONS"):
        report = json.loads(Path(source).read_text())
        assert report["exact3_pin"] == evidence["exact3_pin"]
        prior = {s["name"]: s for s in report["rungs"]["2"] if s["name"].startswith("audit_")}
    with (repo / "mutation-survivors.tsv").open() as stream:
        known = [r for r in csv.DictReader(stream, delimiter="\t") if r["reason"].strip()]
    for module in modules:
        step = prior.get("audit_" + module)
        if step and inputs(module, work, oracle, step["command"]) == step.get(
            "current_inputs_sha256", step["inputs_sha256"]
        ):
            before_audit()
            assert step["audit_pin"] and step["exit"] in (0, 1) and not step["timeouts"]
            assert step["seeded"] == min(40, step["possible"]) > 0
            assert step["seeded"] == step["refused"] + len(step["survivors"])
            def key(row):
                return tuple(row[k] for k in ("file", "line", "was", "became"))
            assert sorted(map(key, step["survivors"])) == sorted(
                key(r) for r in known if r["file"] == module + ".lsrk"
            )
            print("retained", module, step["audit_pin"])
            evidence["rungs"]["2"].append(dict(step, reused=True))
        else:
            audit(module)
