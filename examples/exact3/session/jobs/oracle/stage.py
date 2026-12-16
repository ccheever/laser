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
    shutil.copyfile("../types.lsrk", dest/"types.lsrk")
    for name in ("verifier", "open_worker", "work", "wait_sender"):
        shutil.copyfile(Path("../shared", name+".lsrk"), dest/(name+".lsrk"))
    lines="\n".join(Path(f).read_text() for f in files).splitlines()
    return "\n".join(sorted(lines, key=lambda line: not line.startswith("from ")))+"\n"
