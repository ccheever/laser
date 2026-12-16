"""Reproduce the published join order in scratch, independently of the fleet inventory."""
from pathlib import Path
import shutil
import group as g

def build():
    dest=g.S/"graph"
    if dest.exists():shutil.rmtree(dest)
    dest.mkdir()
    for name in ("shared.lsrk","SEAMS.tsv","GROUPS.tsv","check.sh"):
        shutil.copy2(Path("..")/name,dest/name)
    for name in ("shared","vendor","oracle"):
        shutil.copytree(Path("..")/name,dest/name)
    for manifest in Path("..").glob("*/join.txt"):
        part=dest/manifest.parent.name
        part.mkdir()
        shutil.copy2(manifest,part/manifest.name)
        for f in manifest.read_text().splitlines():
            if f and not f.startswith("#"):
                (part/f).parent.mkdir(exist_ok=True,parents=True)
                shutil.copy2(manifest.parent/f,part/f)
    # The current access manifest already names its owner units. The lead
    # still opens a second list. Keep the two inventories disjoint.
    access=dest/"access/owner/order.txt"
    original=Path("../access/owner/order.txt")
    if original.exists():
        shutil.copytree(original.parent,access.parent,dirs_exist_ok=True)
    else:
        owners=set(Path("../access/owner").glob("*.lsrk"))
        assert owners and all((dest/p.relative_to("..")).is_file() for p in owners)
        access.write_text("")
    admission=Path("../admission/owner.txt")
    shutil.copy2(admission,dest/"admission/owner.txt")
    for f in admission.read_text().splitlines():
        if f and not f.startswith("#"):shutil.copy2(admission.parent/f,dest/"admission"/f)
    # This parent build expects the four private worker units at its root.
    for src in Path("../workers/owner").glob("*.lsrk"):
        target=dest/"workers"/src.name
        assert not target.exists()
        shutil.copy2(src,target)
    # Windows stages shared/surface.lsrk under a private alias. Normalize
    # only the import path in this scratch manifest.
    win=dest/"windows/live.lsrk"
    win.write_text(win.read_text().replace('from "surface_entry.lsrk" import ', 'from "surface.lsrk" import '))
    return g.run([dest/"check.sh","build"],"manifest-graph")

if __name__=="__main__":print(build())
