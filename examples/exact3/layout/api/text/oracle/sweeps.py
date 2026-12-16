"""Verify recorded searches without running kmutate in the main gate."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def inputs(root, name):
    paths = ["oracle/fast.py", "oracle/witness.mjs", "oracle/vectors.jsonl",
             f"oracle/{name}.lsrk", f"oracle/{name}_tests.lsrk"]
    paths += [str(p.relative_to(root)) for p in (root/"vendor").rglob("*.lsrk")]
    if name == "paged":
        paths.append("oracle/span.lsrk")
    if name == "owner":
        paths += ["../shared.lsrk", "../core/budget.lsrk", "../core/pages.lsrk",
                  "../core/lib.lsrk", "../shared/line_holds.lsrk", "../shared/inline_cache.lsrk",
                  "paragraph.lsrk", "shaper.lsrk", "index.lsrk", "lines.lsrk", "intern.lsrk",
                  "oracle/shape_abi.lsrk", "oracle/line_abi.lsrk", "oracle/owner.py"]
    return {p:digest(root/p) for p in sorted(paths)}


def verify():
    manifest = Path("oracle/sweeps.json")
    records = json.loads(manifest.read_text())
    output = {"manifest_sha256":digest(manifest), "searches":{}}
    for name, row in records.items():
        current = inputs(Path("."), name)
        expected = {**row["inputs"], **row["follow_up"]}
        changed = sorted(k for k in current.keys() | expected.keys() if current.get(k)!=expected.get(k))
        if row["pin"] != os.environ["K_PIN"]:
            changed.append("K_PIN")
        report = Path(f"oracle/sweeps/{name}.tsv")
        assert digest(report) == row["report"]
        with report.open() as stream:
            trials = list(csv.DictReader(stream, delimiter="\t"))
        assert 0 < len(trials) <= 40
        assert all(t["file"]==f"text/oracle/{name}.lsrk" for t in trials)
        results = [t["result"] for t in trials]
        assert set(results) <= {"refused", "SURVIVED"}
        # Never turn a source hash mismatch into a killed mutation.
        # Mark stale searches and continue the independent answer tests.
        output["searches"][name] = dict(pin=row["pin"], changed=changed,
            follow_up_files=sorted(row["follow_up"]), sampled=len(trials),
            refused=results.count("refused"), survived=results.count("SURVIVED"))
        if changed:
            print("Historical search only", name, changed, flush=True)
    return output
