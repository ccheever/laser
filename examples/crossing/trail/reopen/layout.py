"""Set up a second, isolated replay with the pair block before pop."""
# @ref LLP 0049.017.011#restoring-room-after-a-pop
from pathlib import Path
import shutil
import sys

root = Path(__file__).resolve().parents[1]
source, target, control = sys.argv[1:]
if control not in ("reopen", "batch"):
    raise ValueError("choose the reopen or batch control")
objects, dest = Path(source).resolve(), Path(target).resolve()
if dest.is_relative_to(root):
    raise ValueError("use a folder outside the source tree")
dest.mkdir()
# The ordinary replay compares reopen against the entries under batch.
# Use the already measured control in this copy.
for name in ("open","outer","settle","gold.o","rain.o","vector"):
    (dest/name).symlink_to(objects/name)
(dest/"batch").symlink_to(objects/control)
trial = dest/"src/examples/crossing/trail"
shutil.copytree(root, trial, ignore=shutil.ignore_patterns("data"))
(trial.parent/"entry").symlink_to(root.parent/"entry")
(dest/"src/crates").symlink_to(root.parents[2]/"crates")
if control == "reopen":
    for f in ("feed.lsrm", "refill.lsrm"):
        shutil.copyfile(root/"reopen"/f, trial/"batch"/f)

# This is the sole change to the reopened graph. Both layouts
# use the same label-based proofs and mutation tests, unchanged.
shutil.copyfile(root/"reopen/pairFirst.lsrm",trial/"reopen/refill.lsrm")
