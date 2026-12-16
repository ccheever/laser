"""Verify the exact inputs of the latest focused mutation runs."""
import csv
import hashlib
import json
import os
from pathlib import Path

directory = Path("oracle/km/audit7")
manifest = directory/"inputs.json"


def inputs():
    files = set(Path(".").glob("*.lsrk"))
    files.update(Path("vendor").rglob("*.lsrk"))
    for pattern in ("*.lsrk", "*.txt", "startup.json", "parts.py", "recheck.py", "startup.py"):
        files.update(Path("oracle").glob(pattern))
    files.discard(Path("oracle/bench.txt"))
    files.update(directory.glob("*.tsv"))
    files.add(directory/"compiler.txt")
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}


def verify_samples(compiler):
    pin = (directory/"compiler.txt").read_text().strip()
    assert compiler == pin, "mutation samples were collected with "+pin
    expected = json.loads(manifest.read_text())
    actual = inputs()
    changed = sorted(k for k in expected.keys() | actual.keys() if expected.get(k)!=actual.get(k))
    assert not changed, ("changed mutation inputs", changed)
    counts = {}
    for file in sorted(directory.glob("*.tsv")):
        with file.open() as stream:
            rows = list(csv.DictReader(stream,delimiter="\t"))
        assert 0 < len(rows) <= 40
        lines = Path(file.stem+".lsrk").read_text().splitlines()
        for row in rows:
            assert row["file"]==file.stem+".lsrk"
            assert row["source"].strip()==lines[int(row["line"])-1].strip()
            assert row["result"]=="refused", row
        counts[file.stem] = len(rows)
    assert counts
    return dict(compiler=pin, sha256=hashlib.sha256(manifest.read_bytes()).hexdigest(), refused=counts)


if __name__ == "__main__":
    print(verify_samples(os.environ["K_PIN"]))
