"""Reproduce the first census discrepancy before any site query can run."""
import os
from pathlib import Path
import re

rust = Path(os.environ.get("RUST_TREE") or os.environ["EXACT3_BASE"])
tests = rust / "engine/core-plan/tests"
apps = rust / "apps"
source = (tests / "census.rs").read_text()
named = source.split("const NAMED:", 1)[1].split("];", 1)[0]
excluded = set(re.findall(r'\(\s*"([^"]+)"\s*,', named))
found = set()
for folder, children, files in os.walk(apps):
    children[:] = [d for d in children if d not in {"target", "node_modules"}]
    if "app.contract" in files:
        found.add(Path(folder).relative_to(apps).as_posix())
assert excluded and excluded <= found
found -= excluded
ledger = (tests / "census.tsv").read_text().splitlines()
stored = {row[1] for line in ledger if (row := line.split("\t"))[0] == "plan" and row[2] == "app"}
print("First line in the pinned ledger", repr(ledger[0]))
print("First line from the pinned directories", repr(f"apps\t{len(found)}"))
print("Extra primary entries", sorted(found - stored))
print("Missing primary entries", sorted(stored - found))
raise SystemExit(int(ledger[0] != f"apps\t{len(found)}" or found != stored))
