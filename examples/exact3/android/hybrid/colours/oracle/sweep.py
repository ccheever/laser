"""Fingerprint the inputs to the two colour replay commands, from the crate root."""
import hashlib
import json
import os
from pathlib import Path


def fingerprint(root):
    sources = {"colours/check.sh", "colours/join.txt", "colours/oracle/vectors.txt",
               "colours/oracle/replay.lsrk", "oracle/group.py", "oracle/check.py",
               "oracle/combined.py", "oracle/shared.py", "oracle/group.lsrk",
               "oracle/group.js", "types.lsrk", "shared/traversal.lsrk",
               "shared/accent.lsrk", "shared/rows_store.lsrk"}
    for path in (root/"colours/join.txt").read_text().splitlines():
        sources.add(str((root/"colours"/path).resolve().relative_to(root)))
    for tree in ["vendor", "colours/vendor"]:
        sources.update(str(p.relative_to(root)) for p in (root/tree).rglob("*") if p.is_file())
    return dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                inputs={p:hashlib.sha256((root/p).read_bytes()).hexdigest() for p in sorted(sources)})


def verify(root):
    stamp = root/"colours/oracle/sweep.json"
    data = json.loads(stamp.read_bytes())
    observed = fingerprint(root)
    if data != observed:
        changed = [p for p, h in observed["inputs"].items() if data["inputs"].get(p) != h]
        raise RuntimeError(f"colour mutation inputs changed. Check compiler pin and {changed}")
    return dict(sha256=hashlib.sha256(stamp.read_bytes()).hexdigest(),
                files=["colours/events.lsrk"], inputs=len(data["inputs"]),
                fast="./colours/check.sh mutant", run="./colours/check.sh replay", jobs=2, maximum=40)


if __name__ == "__main__":
    print(json.dumps(fingerprint(Path.cwd()),indent=2))
