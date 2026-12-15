from pathlib import Path
import shutil


def stage(dest,mode,report):
    text=Path("vendor/base/text.lsrk")
    if mode!="replay":
        snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
        assert text.read_bytes()==(snapshot/text.name).read_bytes()
        report["base"]=snapshot.name
    shutil.copyfile(text,dest/text.name)
    files=Path("sources.order").read_text().splitlines()
    return "\n".join(Path(f).read_text() for f in files if not f.startswith("vendor/"))
