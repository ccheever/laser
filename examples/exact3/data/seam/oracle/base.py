"""Validate direct and transitive base copies, including in a git archive."""
from pathlib import Path
import subprocess
import sys

base = Path("../../base")
roots = [p for p in Path("vendor").rglob("base") if p.parent.name == "vendor"]
assert Path("vendor/base") in roots
for root in sorted(roots):
    subprocess.run([sys.executable, base/"refresh.py", root], check=True)
