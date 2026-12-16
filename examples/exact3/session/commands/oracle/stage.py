"""Use the published sources.order for individual and combined checks."""
from pathlib import Path
import shutil


def stage(dest,mode=None,report=None):
    imports=[]
    body=[]
    for line in Path("sources.order").read_text().splitlines():
        p=Path(line)
        if p.parts[0]=="vendor":
            sibling=Path("../..")/p.parent.name
            if p==Path("vendor/model/tags.lsrk"):
                peer=sibling/p.name
                if peer.is_file():
                    assert p.read_bytes()==peer.read_bytes()
                table,=[r for r in p.read_text().splitlines(keepends=True) if r.startswith("const MODEL_VERDICTS:")]
                body.append(table)
                fixes,=[r for r in p.read_text().splitlines(keepends=True) if r.startswith("const MODEL_FIXES:")]
                body.append(fixes)
                continue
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
