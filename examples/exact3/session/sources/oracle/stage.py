"""Stage the host revision closure with the frozen session records."""
from pathlib import Path
import shutil
import re
from collections import defaultdict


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
    # Contract streams SHA-256 through private digest helpers. Keep its
    # closure separate from the shared digest instance in the lead join.
    provider='from "text.lsrk" import base_validate, base_compare\n'
    for f in ("digest.lsrk","map/revision.lsrk"):
        copy=Path("vendor/contract",Path(f).name)
        if mode!="replay":
            assert copy.read_bytes()==Path("../../contract/cli/locations",f).read_bytes(),copy
        provider+=copy.read_text()+"\n"
    digest=Path("vendor/base/digest.lsrk").read_text()
    provider+="\n".join(re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),s) for s in digest.splitlines())+"\n"
    (dest/"ses_publication.lsrk").write_text(provider.replace("@export_abi\n",""))
    shutil.copyfile("../types.lsrk",dest/"types.lsrk")
    for name in ("source_path.lsrk","source_index.lsrk","shift_capture.lsrk","provenance.lsrk"):
        shutil.copyfile(Path("../shared",name),dest/name)
    # Keep HOST_HEX, host_hash, host_digest and host_revision verbatim.
    src=host.read_text()
    (dest/"host_revision.lsrk").write_text(src[:src.index("// The replacement is staged")])
    source="\n".join(Path(f).read_text() for f in Path("sources.order").read_text().splitlines())
    # The lead replay links a large Wasm stack. Resolve this one arena
    # import in the root, directly from the shared provider, so its loan
    # stays within one module. Standalone builds use the named import.
    if mode=="joined":
        provider=dest/"shift_capture.lsrk"
        body=provider.read_text().replace("pub fn ses_", "fn ses_")
        source=body+"\n"+re.sub(r'^from "shift_capture.lsrk" import .*$',"",source,flags=re.M)
        provider.unlink()
    imports=defaultdict(list)
    body=[]
    for line in source.splitlines():
        if line.startswith("from "):
            name,items=line.split(" import ")
            imports[name].extend(items.split(", "))
        else:
            body.append(line)
    headers=[name+" import "+", ".join(dict.fromkeys(items)) for name,items in imports.items()]
    return "\n".join(headers+body)+"\n"
