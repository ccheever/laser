"""Additional copy-isolated mutation gate for every local implementation file."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def read(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


known = {key(r): r["reason"] for r in read("mutation-survivors.tsv")}
seen = set()
sampled = set()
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
        sampled.add(key(row))
        total += 1
        if row["result"] == "refused":
            refused += 1
        else:
            assert row["result"] == "SURVIVED", row
            seen.add(key(row))
print(total, "kmutate faults,", refused, "refused,", total-refused, "survived")
assert total and seen == set(known) & sampled, (seen - set(known), (set(known) & sampled) - seen)
# Edits to the sources can move an earlier equivalent fault outside
# kmutate's sample. Reproduce each of those separately in a fresh copy.
prior = sorted(set(known) - sampled)
for name, line, old, new in prior:
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)/"copy"
        shutil.copytree(".", root)
        path = root/name
        lines = path.read_text().splitlines(keepends=True)
        index = int(line)-1
        assert old in lines[index], (name, line, old)
        lines[index] = lines[index].replace(old, new, 1)
        path.write_text("".join(lines))
        subprocess.run(["python3", "oracle/fault.py"], cwd=root, check=True,
                       stdout=subprocess.DEVNULL, timeout=90)
        print("rechecked equivalent edit", name, line, old, new)
print(len(prior), "additional equivalent edits rechecked")
