"""Reproduce the focused checks or verify the seeded fault ledger."""
from pathlib import Path
import collections
import csv
import os
import subprocess
import sys

def files():
    with open("coverage.csv") as f:
        complete = {name for row in csv.DictReader(f) if row["status"]=="complete"
                    for name in row["k_paths"].split()}
    return sorted(complete | {"digest.lsrk"})

def read(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))

def verify(directory):
    results = ["file\tseeded\trefused\tsurvived"]
    actual = collections.Counter()
    for name in files():
        rows = read(directory / Path(name).with_suffix(".tsv"))
        statuses = collections.Counter(r["result"] for r in rows)
        assert not set(statuses) - {"refused", "SURVIVED"}, (name,statuses)
        assert len(rows)=={"types.lsrk":0,"digest.lsrk":3}.get(name,40), name
        actual.update(key(r) for r in rows if r["result"]=="SURVIVED")
        results.append(f"{name}\t{len(rows)}\t{statuses['refused']}\t{statuses['SURVIVED']}")
    documented = collections.Counter(key(row) for row in read("mutation-survivors.tsv"))
    assert actual==documented, (actual-documented,documented-actual)
    summary = "\n".join(results)+"\n"
    print(summary,end="")
    return summary

if __name__=="__main__":
    if sys.argv[1]=="bounds":
        for name in files():
            print(name, flush=True)
            subprocess.run([sys.executable,"oracle/mutate.py",name],check=True)
    elif sys.argv[1]=="mutate":
        folder=Path(os.environ["TMPDIR"])/"mutations"
        folder.mkdir(exist_ok=True)
        for name in files():
            cmd = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
            cmd += f"python3 oracle/mutate.py {name}"
            subprocess.run(["kmutate", name, "--root", ".", "--run", cmd, "--out",
                            folder/Path(name).with_suffix(".tsv")], check=True)
        assert verify(folder)==Path("mutation-results.tsv").read_text()
