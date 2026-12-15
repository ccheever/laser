"""Reproduce the focused checks or verify the seeded fault ledger."""
from pathlib import Path
import collections
import csv
import json
import os
import subprocess
import sys

def files():
    return sorted(p.name for p in Path(".").glob("*.lsrk"))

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
        assert all(r["file"]==name for r in rows), name
        actual.update(key(r) for r in rows if r["result"]=="SURVIVED")
        results.append(f"{name}\t{len(rows)}\t{statuses['refused']}\t{statuses['SURVIVED']}")
    documented = collections.Counter(key(row) for row in read("mutation-survivors.tsv"))
    assert actual==documented, (actual-documented,documented-actual)
    summary = "\n".join(results)+"\n"
    print(summary,end="")
    return summary

def seed(name, folder):
    # kmutate exits 1 when it reports survivors. Require the current trial's
    # actual report and check the identities against the reviewed ledger.
    report = folder / Path(name).with_suffix(".tsv")
    report.unlink(missing_ok=True)
    proc = subprocess.run(["kmutate", name, "--root", ".", "--run", f"python3 oracle/mutate.py {name}",
                           "--max", "64", "--jobs", "1", "--seed", "1", "--out", report])
    if proc.returncode not in (0, 1) or not report.is_file():
        raise RuntimeError(f"kmutate {name} failed ({proc.returncode})")
    rows = read(report)
    if proc.returncode == 1 and not any(row["result"] == "SURVIVED" for row in rows):
        raise RuntimeError(f"kmutate {name} returned 1 without survivors")

if __name__=="__main__":
    if sys.argv[1]=="bounds":
        counts={}
        for name in files():
            print(name, flush=True)
            out=subprocess.check_output([sys.executable,"oracle/mutate.py",name],text=True)
            print(out,end="")
            counts[name]=int(out.splitlines()[-1])
        print("Focused checks",sum(counts.values()))
        if "--record" in sys.argv:
            path=Path(os.environ["TMPDIR"])/"evidence.json"
            evidence=json.loads(path.read_text())
            evidence["rung2"]["focused_wasm"]={
                "command":"python3 oracle/audit.py bounds --record",
                "per_file":counts,"invocations":sum(counts.values())}
            path.write_text(json.dumps(evidence,indent=2)+"\n")
    elif sys.argv[1]=="mutate":
        folder=Path(os.environ["TMPDIR"])/"mutations"
        folder.mkdir(exist_ok=True)
        for name in files():
            seed(name, folder)
        assert verify(folder)==Path("mutation-results.tsv").read_text()
