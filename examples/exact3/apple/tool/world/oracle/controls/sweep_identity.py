"""Pin each sampled run to its input bytes, replay cases and compiler."""
import hashlib
import json
import os
from pathlib import Path
import sys

path = Path("oracle/sweeps/provenance.json")


def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def identity(name):
    return dict(source=digest(name + ".lsrk"), cases=digest("oracle/jobs.lsrk"),
                vectors=digest("oracle/vectors.jsonl"),
                report=digest("oracle/sweeps/" + name + ".tsv"))


def joined():
    paths = ["order", *Path("order").read_text().splitlines()]
    return {p: digest(p) for p in paths}


def current_inputs(name):
    files = ["check.sh", "oracle/replay.py", "oracle/sweep.sh", "oracle/controls/sweep_identity.py",
             "oracle/audit.lsrk", "oracle/manifest.lsrk", "oracle/audit.jsonl", "oracle/manifest.jsonl"]
    return dict(**identity(name), joined=joined(), replay={p: digest(p) for p in files})


def verify(names):
    entries = json.loads(path.read_text())
    if set(entries) != set(names):
        raise ValueError("missing or obsolete sweep provenance")
    for name, entry in entries.items():
        expected = current_inputs(name) if "replay" in entry["inputs"] else identity(name)
        if entry["inputs"] != expected:
            raise ValueError("rerun oracle/sweep.sh " + name)
    return {name: entry["compiler_pin"] for name, entry in entries.items()}


if __name__ == "__main__":
    entries = json.loads(path.read_text()) if path.exists() else {}
    for name in sys.argv[1:]:
        entries[name] = dict(compiler_pin=os.environ["K_PIN"], inputs=current_inputs(name), max_faults=40, jobs=2, seed=17)
    path.write_text(json.dumps(entries, indent=2, sort_keys=True) + "\n")
