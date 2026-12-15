"""Check the exact source, replay and result of each recorded mutation trial."""
import csv
import hashlib
import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
files = (root / "sources.txt").read_text().split()
sweep = json.loads((root / "oracle/sweep.json").read_text())

def sha(path):
    return hashlib.sha256((root / path).read_bytes()).hexdigest()

def key(r):
    return tuple(r[x] for x in ("file", "line", "was", "became"))

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

assert set(sweep["files"]) == set(files)
for path, digest in sweep["replay"].items():
    assert sha(path) == digest, f"mutation replay changed: {path}"
allowed = {key(r) for r in read(root / "mutation-survivors.tsv") if r["reason"]}
survivors = set()
faults = []
for name in files:
    record = sweep["files"][name]
    assert sha(name) == record["sha256"], f"refresh mutation trials for {name}"
    lines = (root / name).read_text().splitlines()
    tests = record["trials"]
    if sys.argv[1:] == ["rerun"]:
        tests = read(Path("mutation") / (name + ".tsv"))
        assert len(tests) == len(record["trials"])
    assert any(t["result"] == "refused" for t in tests)
    for t in tests:
        assert t["file"] == name and t["result"] in ("refused", "SURVIVED")
        assert t["source"].strip() == lines[int(t["line"])-1].strip()
        if t["result"] == "SURVIVED":
            survivors.add(key(t))
        t.pop("seconds", None)
        faults.append(t)
assert survivors == allowed, survivors ^ allowed
Path("mutants.json").write_text(json.dumps(faults, indent=2))
print(len(faults), "kmutate trials,", len(survivors), "equivalent")
