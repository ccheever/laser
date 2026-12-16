"""Stage the host revision closure with the frozen session records."""
from pathlib import Path
import shutil


def stage(dest,mode,report):
    host=Path("vendor/host/launch.lsrk")
    if mode!="replay":
        assert host.read_bytes()==Path("../host/launch.lsrk").read_bytes(), f"{host} differs from session/host/launch.lsrk"
    for f in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snap=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snap/f.name).read_bytes(),f
            report.setdefault("base",{})[f.name]=snap.name
            print(f.name,"matches base",snap.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    shutil.copyfile("../types.lsrk",dest/"types.lsrk")
    for name in ("source_path.lsrk","source_index.lsrk","shift_capture.lsrk"):
        shutil.copyfile(Path("../shared",name),dest/name)
    # Keep HOST_HEX, host_hash, host_digest and host_revision verbatim.
    src=host.read_text()
    (dest/"host_revision.lsrk").write_text(src[:src.index("// The replacement is staged")])
    source="\n".join(Path(f).read_text() for f in Path("sources.order").read_text().splitlines())
    lines=source.splitlines()
    return "\n".join([s for s in lines if s.startswith("from ")]+[s for s in lines if not s.startswith("from ")])+"\n"
