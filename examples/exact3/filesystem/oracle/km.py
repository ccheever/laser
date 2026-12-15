"""Additional copy-isolated mutation gate for every local implementation file."""
import csv
import os
from pathlib import Path
import subprocess


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def read(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


known = {key(r): r["reason"] for r in read("mutation-survivors.tsv")}
seen = set()
total = refused = 0
for name in Path("order").read_text().split():
    if name == "tests" or name.endswith("_tests"):
        continue
    path = Path(os.environ["TMPDIR"]) / f"{name}.tsv"
    cmd = ["kmutate", name + ".lsrk", "--root", ".", "--run", "python3 oracle/fault.py",
           "--jobs", "2", "--timeout", "90", "--out", path]
    path.unlink(missing_ok=True)
    proc = subprocess.run(cmd)
    rows = read(path)
    survivors = [row for row in rows if row["result"] == "SURVIVED"]
    assert proc.returncode == int(bool(survivors))
    for row in rows:
        total += 1
        if row["result"] == "refused":
            refused += 1
        else:
            assert row["result"] == "SURVIVED", row
            seen.add(key(row))
print(total, "kmutate faults,", refused, "refused,", total-refused, "survived")
assert total and seen == set(known), (seen - set(known), set(known) - seen)
