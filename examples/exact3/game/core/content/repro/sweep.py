"""Recompute the inputs to the seed-37 sample before reusing its results."""
import csv
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

group = Path(__file__).resolve().parents[1]
def inputs():
    os.chdir(group)
    files = [Path("join"), *map(Path, Path("join").read_text().splitlines()),
             Path("native_owner.lsrk")]
    files += [p for p in Path("oracle").rglob("*") if p.is_file() and p.suffix not in (".tsv", ".pyc")]
    contents = {p: p.read_bytes() for p in files}
    contents[Path("providers.lsrk")] = subprocess.check_output([sys.executable, "oracle/providers.py"])
    contents[Path("providers")] = subprocess.check_output(
        [sys.executable, "oracle/owner.py"], env={**os.environ, "GROUP": str(group)})
    h = hashlib.sha256()
    for path, data in sorted(contents.items()):
        h.update(str(path).encode() + b"\0" + hashlib.sha256(data).digest())
    return h.hexdigest()


def verify(pin):
    digest = inputs()
    with Path("oracle/sample-11-inputs.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert sorted(row["file"] for row in rows) == ["look_error.lsrk", "native_owner.lsrk", "resource.lsrk", "style.lsrk", "tracking.lsrk"]
    if any((row["compiler"], row["sha256"]) != (pin, digest) for row in rows):
        print("Changed compiler or inputs. No recorded mutation sample reused.", file=sys.stderr)
        return
    with Path("mutation-survivors.tsv").open() as f:
        reasons = {(r["file"], r["line"], r["was"], r["became"])
                   for r in csv.DictReader(f, delimiter="\t") if r["reason"].strip()}
    refused = equivalent = 0
    for row in rows:
        stem = Path(row["file"]).stem.replace("_", "-")
        with Path(f"oracle/sample-11-{stem}.tsv").open() as f:
            faults = list(csv.DictReader(f, delimiter="\t"))
        assert len(faults) == 8
        for fault in faults:
            assert fault["file"] == row["file"]
            if fault["result"] == "refused":
                refused += 1
            else:
                key = (fault["file"], fault["line"], fault["was"], fault["became"])
                assert fault["result"] == "SURVIVED" and key in reasons, fault
                equivalent += 1
    print("Verified recorded seed-37 mutation sample", refused, "refused,",
          equivalent, "documented equivalent on", pin, digest)


if __name__ == "__main__":
    verify(Path("compiler-pin").read_text().strip())
