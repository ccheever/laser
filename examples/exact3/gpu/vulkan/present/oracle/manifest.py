"""Stage only the production manifests for an independent link check."""
import os
from pathlib import Path
import shutil
import subprocess

root=Path.cwd().parent
dest=Path(os.environ["S"])/"manifest"
if dest.exists():
    shutil.rmtree(dest)
dest.mkdir()
for directory in ("shared","vendor","oracle"):
    shutil.copytree(root/directory,dest/directory)
for name in ("GROUPS.tsv","SEAMS.tsv","shared.lsrk"):
    shutil.copyfile(root/name,dest/name)
for join in root.glob("*/join.txt"):
    group=dest/join.parent.name
    group.mkdir()
    shutil.copyfile(join,group/"join.txt")
    for name in join.read_text().splitlines():
        if name and not name.startswith("#"):
            (group/name).parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(join.parent/name,group/name)
    excluded=sorted(p.name for p in join.parent.glob("*.lsrk") if not (group/p.name).exists())
    if excluded:
        print("Outside",join.parent.name,"manifest",excluded,flush=True)
        assert join.parent!=Path.cwd()
subprocess.run(["python3","oracle/combined.py","build"],cwd=dest,check=True,
               env={**os.environ,"CARGO_TARGET_DIR":str(dest/"target")})
