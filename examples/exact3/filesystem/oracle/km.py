"""Additional copy-isolated mutation gate for every local implementation file."""
import csv
import hashlib
import json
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


# Updates 6 and 7 preserve previous measurements only for unchanged inputs.
# A changed original vector, test or runner invalidates the saved results.
def digest(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()


saved = json.loads(Path("oracle/prior-sweep.json").read_text())
same_inputs = all(digest(p) == h for p, h in saved["inputs"].items())
retained = {}
# The standalone NT module has its own import tests and mutation gate.
known = {key(r): r["reason"] for r in read("mutation-survivors.tsv")
         if r["file"] != "shared/fs_nt.lsrk"}
seen = set()
sampled = set()
total = refused = 0
for name in Path("order").read_text().split():
    if name == "tests" or name.endswith("_tests"):
        continue
    filename = name + ".lsrk"
    prior = saved["files"].get(filename)
    if same_inputs and prior and digest(filename) == prior["sha256"]:
        retained[filename] = prior
        continue
    path = Path(os.environ["TMPDIR"]) / (Path(name).name + ".tsv")
    run = "python3 oracle/fault.py"
    if name == "shared/fs_directory":
        run += " && bash oracle/shared.sh"
    cmd = ["kmutate", name + ".lsrk", "--root", ".", "--run", run,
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
if retained:
    previous = dict(saved, files=retained)
    if len(retained) != len(saved["files"]):
        previous.pop("extra_equivalences")
    print("Retained kmutate results", json.dumps(previous))
print(total, "kmutate faults,", refused, "refused,", total-refused, "survived")
assert (total or retained) and seen == set(known) & sampled, (seen - set(known), (set(known) & sampled) - seen)
# Edits to the sources can move an earlier equivalent fault outside
# kmutate's sample. Reproduce each of those separately in a fresh copy.
prior = sorted(k for k in set(known) - sampled if k[0] not in retained)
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
