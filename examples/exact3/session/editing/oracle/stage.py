from pathlib import Path
import shutil


def stage(dest,mode,report):
    for text in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert text.read_bytes()==(snapshot/text.name).read_bytes()
            report["base"]=snapshot.name
        shutil.copyfile(text,dest/text.name)
    for name in ("source_path","staged"):
        provider=Path("../shared",name+".lsrk")
        shutil.copyfile(provider,dest/provider.name)
    files=Path("sources.order").read_text().splitlines()
    source="\n".join(Path(f).read_text() for f in files if not f.startswith("vendor/"))
    # Collect imports first for independent module compilation.
    lines=source.splitlines()
    return "\n".join([s for s in lines if s.startswith("from ")]+[s for s in lines if not s.startswith("from ")])+"\n"
