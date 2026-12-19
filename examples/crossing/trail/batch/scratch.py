"""Add just the extra writer scratch to each existing vector caller."""
# @ref LLP 0049.017.011#replacing-the-writer
from pathlib import Path
import sys

# @ref LLP 0049.017.011#carrying-state-through-blocks
previous, *callers = map(Path, sys.argv[2:])
extra = {"batch": ["x10", "x11", "x12"], "wide": ["x13", "x14", "x15"]}[sys.argv[1]]
for file in callers:
    before = file.read_text()
    decl, = [s for s in before.splitlines() if s.strip().startswith("clobber ")]
    if any(name in decl for name in extra) or before != (previous / file.name).read_text():
        raise ValueError("unexpected caller " + file.name)
    file.write_text(before.replace(decl, decl + "," + ",".join(extra), 1))
    print(file.name, "added", *extra)
