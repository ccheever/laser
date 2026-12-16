"""Reconcile the recorded sweep inputs and classify the tests actually run."""
import csv
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify(g):
    evidence = g["evidence"]
    counts = g["counts"]
    base = Path(g["rel"])
    manifest = json.loads(Path("oracle/mutation-inputs.json").read_text())
    fingerprint = manifest.pop("fingerprint")
    assert fingerprint == digest(json.dumps(manifest, sort_keys=True).encode())
    assert manifest["compiler"] == evidence["laser_pin"]
    assert manifest["reference"] == evidence["rust_pin"]
    # Resolve crate inputs in the copy under test, even with TINY_DRIVER.
    hashes = manifest["sha256"]
    for name, expected in hashes.items():
        path = Path(name)
        local = path.relative_to(base) if base in path.parents else g["exact"]/path
        assert digest(local.read_bytes()) == expected, ("changed sweep input", name)
    for src in list(Path().rglob("*.lsrk")) + [Path("check.sh"), Path("oracle/config.py")]:
        assert str(base/src) in hashes, ("missing sweep input", src)
    tables = {}
    for src in sorted(Path().glob("*.lsrk")):
        tag = src.stem
        file = "mutations" if tag == g["c"].name else tag
        path = Path("oracle")/(file+".tsv")
        assert str(base/path) in hashes
        lines = src.read_text().splitlines()
        with path.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert rows
        for row in rows:
            assert row["file"] == src.name and row["result"] in ("refused", "SURVIVED")
            assert lines[int(row["line"])-1].strip() == row["source"].strip(), row
        refused = sum(row["result"] == "refused" for row in rows)
        assert [refused, len(rows)] == manifest["refused_and_total"][tag]
        tables[tag] = dict(table=str(path), sha256=hashes[str(base/path)],
                           source_sha256=hashes[str(base/src)], refused=refused, tried=len(rows))
    assert tables.keys() == manifest["refused_and_total"].keys()
    evidence["sweep"] = dict(manifest="oracle/mutation-inputs.json", fingerprint=fingerprint,
                             compiler=manifest["compiler"], seed=manifest["seed"], tables=tables)
    counts["sampled"] = sum(row["tried"] for row in tables.values())
    counts["sampled_refused"] = sum(row["refused"] for row in tables.values())
    groups = dict(adapter=0, stock=0, portable=0)
    integrated = set(g["c"].tests) | {"sidecar"}
    for name, test in evidence["tests"].items():
        group = "adapter" if name in integrated else "stock"
        if name.startswith("portable/"):
            group = "portable"
        test["group"] = group
        groups[group] += test["passed"]
    for group, n in groups.items():
        counts["rust_"+group] = n
    print("verified", tables, groups, flush=True)
