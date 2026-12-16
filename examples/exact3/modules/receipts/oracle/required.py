"""Detect deleted adapter calls before discovering entries for the live faults."""
from collections import Counter
from pathlib import Path
import re

def sites(adapter):
    pattern = re.compile(r"\bfn\s+(\w+)|\bk::((?:oa|db|nt|rc)_\w+)\s*\(|\brun\(\s*(\d+),")
    for path in sorted(adapter.glob("*.rs")):
        caller = None
        for fn, entry, op in pattern.findall(path.read_text()):
            if fn:
                caller = fn
            else:
                yield f"{path.name} {caller} {entry or 'rc_run.' + op}"

def verify(root):
    expected = Counter((root / "calls.txt").read_text().splitlines())
    actual = Counter(sites(root / "adapter"))
    if not expected or expected != actual:
        raise SystemExit(f"adapter call inventory mismatch. Missing {expected-actual}, extra {actual-expected}")

if __name__ == "__main__":
    verify(Path(__file__).parent)
