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
    return g.run([dest/"check.sh","build"],"manifest-graph")

if __name__=="__main__":print(build())
