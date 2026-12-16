"""Fingerprint the inputs to the two text replay commands, from the crate root."""
import hashlib
import json
import os
from pathlib import Path


def fingerprint(root):
    sources = {"text/check.sh", "text/join.txt", "text/oracle/vectors.txt",
               "text/oracle/replay.lsrk", "oracle/group.py", "oracle/check.py",
               "oracle/combined.py", "oracle/shared.py", "oracle/group.lsrk",
               "oracle/group.js", "types.lsrk", "shared/shaper.lsrk",
               "shared/faces.lsrk", "shared/paragraph.lsrk"}
    for path in (root/"text/join.txt").read_text().splitlines():
        sources.add(str((root/"text"/path).resolve().relative_to(root)))
    for tree in ["vendor", "text/vendor"]:
        sources.update(str(p.relative_to(root)) for p in (root/tree).rglob("*") if p.is_file())
    return dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                inputs={p:hashlib.sha256((root/p).read_bytes()).hexdigest() for p in sorted(sources)})


def verify(root):
    stamp = root/"text/oracle/sweep.json"
    data = json.loads(stamp.read_bytes())
    observed = fingerprint(root)
    if data != observed:
        changed = [p for p, h in observed["inputs"].items() if data["inputs"].get(p) != h]
        raise RuntimeError(f"text mutation inputs changed. Check compiler pin and {changed}")
    return dict(sha256=hashlib.sha256(stamp.read_bytes()).hexdigest(),
                files=["text/boot.lsrk","text/measure.lsrk"], inputs=len(data["inputs"]),
                fast="./text/check.sh mutant", run="./text/check.sh replay", jobs=2, maximum=40)


if __name__ == "__main__":
    print(json.dumps(fingerprint(Path.cwd()),indent=2))
