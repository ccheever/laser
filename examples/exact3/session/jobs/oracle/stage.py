"""The standalone and resident archives compile the same bytes."""
from pathlib import Path
import shutil


def stage(dest,mode,report):
    for f in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snapshot/f.name).read_bytes(),f
            report.setdefault("base",{})[f.name]=snapshot.name
            print(f.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    files=Path("sources.order").read_text().splitlines()
    return "\n".join(Path(f).read_text() for f in files)
