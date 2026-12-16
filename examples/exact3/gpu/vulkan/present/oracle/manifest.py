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
    owner=join.parent/"owner"
    if group.name=="workers":
        # combined.py expects these four independent owner units at
        # the group root. Preserve their bytes and stage each once.
        for path in owner.glob("*.lsrk"):
            assert not (group/path.name).exists()
            shutil.copyfile(path,group/path.name)
            print("Staged",path.relative_to(root),"at",group.name+"/"+path.name,flush=True)
    if group.name=="admission":
        listing=join.parent/"owner.txt"
        shutil.copyfile(listing,group/listing.name)
        for name in listing.read_text().splitlines():
            shutil.copyfile(join.parent/name,group/name)
    if group.name=="access" and not (owner/"order.txt").exists():
        # All access owner paths moved into join.txt. Require coverage
        # before supplying the obsolete additional manifest in scratch.
        assert all((group/"owner"/p.name).read_bytes()==p.read_bytes() for p in owner.glob("*.lsrk"))
        (group/"owner/order.txt").write_text("")
        print("Access owner files already listed in join.txt",flush=True)
    for path in [*join.parent.glob("*.lsrk"),*owner.glob("*.lsrk")]:
        output=group/path.relative_to(join.parent)
        if group.name=="workers" and path.parent==owner:
            output=group/path.name
        assert output.read_bytes()==path.read_bytes(),path
# The windows harness aliases shared/surface.lsrk to avoid a basename
# collision with its own source. Use the canonical import for this join.
live=dest/"windows/live.lsrk"
if live.exists() and 'from "surface_entry.lsrk"' in live.read_text():
    assert "imports['surface_entry.lsrk']=Path('../shared/surface.lsrk').read_bytes()" in (root/"windows/oracle/run.py").read_text()
    live.write_text(live.read_text().replace('from "surface_entry.lsrk"', 'from "surface.lsrk"'))
    print("Resolved windows/live.lsrk surface_entry alias to shared/surface.lsrk",flush=True)
subprocess.run(["python3","oracle/combined.py","build"],cwd=dest,check=True,
               env={**os.environ,"CARGO_TARGET_DIR":str(dest/"target")})
