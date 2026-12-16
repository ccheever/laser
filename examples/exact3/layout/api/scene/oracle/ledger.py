"""Hashes that name what a recorded mutation sweep was computed on.

A file's sweep holds while its K, everything its sweep command reads (the
other scene K files, the shared and vendored K joined before them, the
vectors, the K tests and the scripts) and the compiler pin are unchanged.
"""
import csv
import hashlib
from pathlib import Path

# Read by oracle/fault.py in both stages of a fault's run.
INPUTS = ["oracle/vectors.xz", "oracle/roots.txt", "oracle/replay.lsrk", "oracle/private.lsrk",
          "oracle/fault.lsrk", "oracle/regressions.lsrk", "oracle/protocol.lsrk",
          "oracle/fault.py", "oracle/replay.py", "oracle/sweep.py", "oracle/ledger.py"]
FIELDS = ["file", "k_sha256", "inputs_sha256", "compiler", "possible", "tried", "refused",
          "timeout", "survived_fast", "survived"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def hashes(file, producers):
    """(K hash, inputs hash) for one implementation file. producers is the
    joined K that precedes the scene sources."""
    others = [p for p in Path("SOURCES").read_text().split() if Path(p).name != Path(file).name]
    parts = [("producers", sha(producers.encode()))]
    parts += [(p, sha(Path(p).read_bytes())) for p in sorted(others) + INPUTS]
    return sha(Path(file).read_bytes()), sha("\n".join(f"{a} {b}" for a, b in parts).encode())


def read(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify(producers, pin):
    """Every implementation file has a recorded sweep on its current hashes,
    and every survivor of that sweep has a reason in the ledger."""
    sweeps = {r["file"]: r for r in read("mutation-sweeps.tsv")}
    files = [Path(p) for p in Path("SOURCES").read_text().split()]
    assert set(sweeps) == {f.name for f in files}, (set(sweeps), [f.name for f in files])
    stale = []
    for f in files:
        k, inputs = hashes(f, producers)
        r = sweeps[f.name]
        if (r["k_sha256"], r["inputs_sha256"], r["compiler"]) != (k, inputs, pin):
            stale.append(f.name)
    assert not stale, f"sweep stale for {stale}: run ./check.sh mutate and commit its tables"
    ledger = read("mutation-survivors.tsv")
    for r in ledger:
        s = sweeps[r["file"]]
        assert (r["k_sha256"], r["inputs_sha256"], r["compiler"]) == (s["k_sha256"], s["inputs_sha256"], s["compiler"]), r
        assert r["reason"].strip(), r
    for name, r in sweeps.items():
        assert sum(x["file"] == name for x in ledger) == int(r["survived"]), name
    return {name: {k: r[k] for k in ("possible", "tried", "refused", "timeout", "survived_fast", "survived")}
            for name, r in sweeps.items()}
