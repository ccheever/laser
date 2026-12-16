from pathlib import Path
import shutil


def compression():
    import re
    raw=Path("vendor/base/digest.lsrk").read_text()
    body=raw[raw.index("const base_SHA256_K_ROM"):raw.index("// Exercise the same final-block")].rstrip()
    return re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),body.replace("base_","ses_host_block_"),flags=re.M)


def stage(dest,report):
    assert compression() in Path("parts.lsrk").read_text()
    snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
    for path in Path("vendor/base").glob("*.lsrk"):
        assert path.read_bytes()==(snapshot/path.name).read_bytes(),path
        print(path,"matches base",snapshot.name,flush=True)
        shutil.copyfile(path,dest/path.name)
    report["base"]=snapshot.name
    host=Path("vendor/host/build.lsrk")
    assert host.read_bytes()==Path("../host/build.lsrk").read_bytes()
    span=host.read_text().split("pub fn host_changed")[0].strip()
    span=span.replace("host_boundary","ses_host_boundary").replace("host_splice","ses_host_design")
    assert span in Path("splice.lsrk").read_text().replace("@export_abi\n","")
    parts=[Path("../editing/lines.lsrk"),Path("../jobs/paint_requests.lsrk")]
    parts.extend(Path(f) for f in Path("sources.order").read_text().split() if not f.startswith("vendor/"))
    imports={}
    body=[]
    for file in parts:
        for line in file.read_text().splitlines():
            if line.startswith('from "'):
                provider,names=line.split(" import ")
                if file.name=="paint_requests.lsrk" and names=="base_digits": continue
                if provider in ('from "editing.lsrk"','from "jobs.lsrk"'):
                    continue
                imports.setdefault(provider,{}).update(dict.fromkeys(names.split(", ")))
            else:
                body.append(line)
    front=[f"{p} import {', '.join(names)}" for p,names in imports.items()]
    return "\n".join(front+body)+"\n"
