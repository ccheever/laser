"""The Laser of one side, as its authors get it: laser_for.py COMMIT FOLDER puts `r/` of that commit there, without its tests and without what belongs to working on it.

Both sides are made the same way, from git, so that nothing that lies around here gets into one of them."""
import io
import shutil
import subprocess as sp
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECKER = Path("r/blocks/.lake/build/bin/blocks")           # built by Lean, and the same for both, as r/blocks has not changed in between


def main(commit, to):
    to = Path(to)
    if sp.run(["git", "diff", "--quiet", "4ccd405dba", commit, "--", "r/blocks"], cwd=ROOT).returncode:
        return "r/blocks has changed, so each side needs a checker of its own"
    text = sp.run(["git", "archive", commit, "r"], cwd=ROOT, capture_output=True, check=True).stdout
    with tarfile.open(fileobj=io.BytesIO(text)) as t:
        t.extractall(to, [m for m in t.getmembers() if not m.name.startswith("r/tests")])
    (to / CHECKER).parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / CHECKER, to / CHECKER)


sys.exit(main(*sys.argv[1:]))
