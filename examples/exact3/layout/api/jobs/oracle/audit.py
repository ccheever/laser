"""Check kmutate's report against each exact, reviewed equivalent change."""
from collections import Counter
from pathlib import Path
import csv
import hashlib
import json
import os
import sys


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def identity(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def inspect(name):
    path = Path(os.environ["CARGO_TARGET_DIR"]) / "layout-jobs" / (name + ".tsv")
    rows = read(path)
    assert len(rows) == 40 and all(r["file"] == name for r in rows)
    source = Path(name).read_text().splitlines()
    for record in rows:
        assert source[int(record["line"])-1].strip().startswith(record["source"].strip()), record
    counts = Counter(r["result"] for r in rows)
    assert not counts.keys() - {"refused", "SURVIVED"}, counts
    survived = Counter(identity(r) for r in rows if r["result"] == "SURVIVED")
    expected = Counter(identity(r) for r in read(Path("mutation-survivors.tsv")) if r["file"] == name)
    assert survived == expected, (survived, expected)
    return dict(sha256=hashlib.sha256(Path(name).read_bytes()).hexdigest(),
                seeded=len(rows), refused=counts["refused"], equivalent=counts["SURVIVED"])


if __name__ == "__main__":
    files = Path("SOURCES").read_text().split()
    consumers = Path("CONSUMERS").read_text().split()
    result = {name: inspect(name) for name in sys.argv[1:] or files+consumers}
    target=Path(os.environ["CARGO_TARGET_DIR"])/"layout-jobs"
    for manifest,output in [(files,"mutations.json"),(consumers,"seam-mutations.json")]:
        if set(manifest)<=set(result):
            subset={name:result[name] for name in manifest}
            (target/output).write_text(json.dumps(subset,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))
