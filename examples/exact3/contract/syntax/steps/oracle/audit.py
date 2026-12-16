"""Verify the exact K, replay, vendor bytes and compiler behind a sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
files = (root / "sources.txt").read_text().split()
rerun = sys.argv[1:] == ["rerun"]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def key(r):
    return tuple(r[x] for x in ("file", "line", "was", "became"))

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

replay = ["focus.py", "trial.py", "wasm.js", "limits.js", "calls.bin.zlib",
          "extra-calls.bin.zlib", "launch.txt", "mutate.sh"]
base = root.parent / "vendor/base"
identity = {
    "compiler": os.environ["K_PIN"],
    "seed": 1017,
    "replay": {name: sha(root/"oracle"/name) for name in replay},
    "vendor": {str(p.relative_to(base)): sha(p) for p in sorted(base.rglob("*")) if p.is_file()},
    "sources": {name: sha(root/name) for name in files},
}
if rerun:
    sweep = dict(identity, files={})
else:
    sweep = json.loads((root / "oracle/sweep.json").read_text())
    for k,v in identity.items():
        assert sweep[k] == v, f"mutation inputs changed ({k}), refresh with ./check.sh mutate"
    assert set(sweep["files"]) == set(files)
allowed = {key(r) for r in read(root / "mutation-survivors.tsv") if r["reason"]}
survivors = set()
faults = []
for name in files:
    lines = (root/name).read_text().splitlines()
    if rerun:
        tests = read(Path("mutation") / (name + ".tsv"))
        for t in tests:
            t.pop("seconds", None)
        sweep["files"][name] = tests
    tests = sweep["files"][name]
    count = 8 if name in ("entry.lsrk","state.lsrk") else 4 if name in (
        "json.lsrk","midi.lsrk","gestures.lsrk") else 2
    assert len(tests) == count and any(t["result"] == "refused" for t in tests), name
    for t in tests:
        assert t["file"] == name and t["result"] in ("refused","SURVIVED")
        assert t["source"].strip() == lines[int(t["line"])-1].strip()
        if t["result"] == "SURVIVED":
            survivors.add(key(t))
        faults.append(t)
assert survivors == allowed, survivors ^ allowed
Path("sweep.json").write_text(json.dumps(sweep,indent=2)+"\n")
Path("mutants.json").write_text(json.dumps(faults,indent=2))
print(len(faults), "kmutate trials,", len(survivors), "equivalent")
