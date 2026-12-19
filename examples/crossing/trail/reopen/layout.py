"""Build an isolated pair-first or incremental replay next to the control."""
# @ref LLP 0049.017.011#restoring-room-after-a-pop
from pathlib import Path
import shutil
import sys

root = Path(__file__).resolve().parents[1]
source, target, control, *opt = sys.argv[1:]
# @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
increment = opt in (["increment"], ["shared"])
if opt and not increment:
    raise ValueError("expected increment or shared")
if control != "batch" and control != ("pairFirst" if increment else "reopen"):
    raise ValueError("choose batch or the preceding layout")
objects, dest = Path(source).resolve(), Path(target).resolve()
if dest.is_relative_to(root):
    raise ValueError("use a folder outside the source tree")
dest.mkdir()
# The ordinary replay compares reopen against the entries under batch.
# Use the already measured control in this copy.
for name in ("open","outer","settle","gold.o","rain.o","vector"):
    (dest/name).symlink_to(objects/name)
(dest/"batch").symlink_to(objects/("batch" if control == "batch" else "reopen"))
trial = dest/"src/examples/crossing/trail"
shutil.copytree(root, trial, ignore=shutil.ignore_patterns("data"))
(trial.parent/"entry").symlink_to(root.parent/"entry")
(dest/"src/crates").symlink_to(root.parents[2]/"crates")
if control != "batch":
    second = "pairFirst" if increment else "refill"
    shutil.copyfile(root/"reopen/feed.lsrm", trial/"batch/feed.lsrm")
    shutil.copyfile(root/"reopen"/(second+".lsrm"), trial/"batch/refill.lsrm")

# Every replay uses identical loop and transfer proof sources.
if increment:
    folder = root/"increment"
    shutil.copyfile(folder/"renew.rs", trial/"reopen/renew.rs")
    if opt == ["shared"]:
        folder = folder/"shared"
    for f in ("feed.lsrm", "refill.lsrm"):
        shutil.copyfile(folder/f, trial/"reopen"/f)
else:
    shutil.copyfile(root/"reopen/pairFirst.lsrm", trial/"reopen/refill.lsrm")
