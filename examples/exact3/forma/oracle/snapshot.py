"""Run from one immutable source snapshot even when writers are active."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
for name in ("CARGO_TARGET_DIR", "LASER_CACHE_DIR", "RUST_TREE"):
    os.environ[name] = str(Path(os.environ[name]).resolve())
work = Path(os.environ["CARGO_TARGET_DIR"]) / "forma-check"
# Concurrent standalone group builds may replace dev-dependency
# artifacts between a stock suite and its rustdoc invocation. Keep the
# entire sequential root run on a separate target, including children
# whose shell sources the lane environment again.
os.environ["FORMA_CRATE_TARGET"] = str(work.parent / "root-stock")
dest = work / "input"
filename = "baseline.json" if sys.argv[1:] == ["bench"] else "evidence.json"
if dest.exists():
    shutil.rmtree(dest)


def ignore(directory, entries):
    skip = {".git", "__pycache__"}
    if Path(directory) == root:
        skip.add(filename)
    for name in entries:
        if Path(directory) / name == work or Path(directory) / name == work.parent:
            skip.add(name)
    return skip


shutil.copytree(root, dest, symlinks=True, ignore=ignore)
script = "oracle/check.py" if sys.argv[1:] else "oracle/aggregate.py"
proc = subprocess.run([sys.executable, script, *sys.argv[1:]], cwd=dest)
if (dest / filename).is_file():
    shutil.copyfile(dest / filename, root / filename)
elif proc.returncode == 0:
    raise RuntimeError("missing evidence for completed run")
sys.exit(proc.returncode)
