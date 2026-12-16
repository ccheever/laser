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


def provenance(root, name, pin):
    # Hash the complete test inputs, including vectors embedded by check.py,
    # imports and sibling vendor copies. Historical runs keep their own key.
    root = root.resolve()
    api = root.parent
    inputs = {root/name, root/"oracle/check.py", root/"oracle/vectors.txt",
              root/"oracle/calls.json", root/"check.sh"}
    inputs.update((root/"oracle").glob("*.lsrk"))
    inputs.update((root/"oracle").glob("*.py"))
    inputs.discard(root/"oracle/audit.py")  # report writer, never in a test
    inputs.update(p for p in api.rglob("*.lsrk") if "oracle" not in p.relative_to(api).parts)
    h = hashlib.sha256((pin+"\n"+name+"\n").encode())
    for path in sorted(inputs):
        h.update(path.relative_to(api).as_posix().encode()+b"\0")
        h.update(hashlib.sha256(path.read_bytes()).digest())
    return dict(compiler=pin, inputs_sha256=h.hexdigest())


def inspect(name):
    path = Path(os.environ["CARGO_TARGET_DIR"]) / "layout-jobs" / (name + ".tsv")
    rows = read(path)
    expected_count = 30 if name == "deterministic.lsrk" else 40
    assert len(rows) == expected_count and all(r["file"] == name for r in rows)
    source = Path(name).read_text().splitlines()
    for record in rows:
        assert source[int(record["line"])-1].strip().startswith(record["source"].strip()), record
    counts = Counter(r["result"] for r in rows)
    assert not counts.keys() - {"refused", "SURVIVED"}, counts
    survived = Counter(identity(r) for r in rows if r["result"] == "SURVIVED")
    expected = Counter(identity(r) for r in read(Path("mutation-survivors.tsv")) if r["file"] == name)
    assert survived == expected, (survived, expected)
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    return dict(**provenance(Path.cwd(), name, pin),
                sha256=hashlib.sha256(Path(name).read_bytes()).hexdigest(),
                seeded=len(rows), refused=counts["refused"], equivalent=counts["SURVIVED"])


if __name__ == "__main__":
    files = Path("SOURCES").read_text().split()
    consumers = Path("CONSUMERS").read_text().split()
    result = {name: inspect(name) for name in sys.argv[1:] or files+consumers}
    target=Path(os.environ["CARGO_TARGET_DIR"])/"layout-jobs"
    for manifest,output in [(files,"mutations.json"),(consumers,"seam-mutations.json")]:
        if set(manifest) & set(result):
            subset=json.loads((Path("oracle")/output).read_text())
            subset.update({name:result[name] for name in manifest if name in result})
            (target/output).write_text(json.dumps(subset,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))
