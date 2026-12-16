"""Use the published sources.order for individual and combined checks."""
from pathlib import Path
import shutil


def stage(dest):
    imports=[]
    body=[]
    for line in Path("sources.order").read_text().splitlines():
        p=Path(line)
        if p.parts[0]=="vendor":
            sibling=Path("../..")/p.parent.name
            peer=sibling/("snapshot/007" if p.parent.name=="base" else "shared")/p.name
            if peer.is_file():
                assert p.read_bytes()==peer.read_bytes(),p
            shutil.copyfile(p,dest/p.name)
            continue
        for line in p.read_text().splitlines(keepends=True):
            if line.startswith("from "):
                if line not in imports:
                    imports.append(line)
            else:
                body.append(line)
    return "".join(imports+body)
