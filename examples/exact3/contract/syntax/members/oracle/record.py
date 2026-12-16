"""Reuse a seeded sweep only for the identical module and focused replay."""
import hashlib
import json
import os
from pathlib import Path
import sys

from audit import focused

root = Path(__file__).resolve().parents[1]

def signature(name, lines):
    prev = Path.cwd()
    try:
        os.chdir(root)
        program = Path(name + ".lsrk").read_bytes() + b"\0" + focused(name).encode()
    finally:
        os.chdir(prev)
    return dict(source_and_cases=hashlib.sha256(program).hexdigest(),
                results=hashlib.sha256("".join(lines).encode()).hexdigest())

def records(name, path):
    header, *rows = Path(path).read_text().splitlines(keepends=True)
    return [header] + [r for r in rows if r.startswith(name + ".lsrk\t")]

def manifest(pin_for):
    result = {}
    for module in (root / "sources.txt").read_text().splitlines():
        name = Path(module).stem
        rows = records(name, "mutations.tsv")
        assert len(rows) == 13
        result[name] = dict(compiler=pin_for(name), **signature(name, rows))
    Path("sweep.json").write_text(json.dumps(result, indent=2) + "\n")

def reuse(name):
    meta = json.loads((root / "oracle/sweep.json").read_text())[name]
    pin = meta.pop("compiler")
    lines = records(name, root / "oracle/mutations.tsv")
    if signature(name, lines) != meta:
        return False
    Path(name + ".tsv").write_text("".join(lines))
    Path(name + ".pin").write_text(pin + "\n")
    print(f"{name}: retained seed 41 sweep under {pin}")
    return True

if __name__ == "__main__":
    sys.exit(0 if reuse(sys.argv[1]) else 1)
