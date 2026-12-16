import os, re, shutil
from pathlib import Path

def assemble(dest,mode,report):
    env=os.environ
    rows=Path("vendor/contract/development.lsrk").read_text()
    assert rows.replace("pub fn ","fn ").replace('"shared.lsrk"','"contract/shared.lsrk"')==Path("table_rows.lsrk").read_text()
    shutil.copyfile(env.get("SES_TYPES","../types.lsrk"),dest/"types.lsrk")
    shutil.copyfile("inspect_model.lsrk",dest/"inspect_model.lsrk")
    imports={}
    body=[]
    order=Path("sources.order").read_text().splitlines()
    # The checkpoint is already borrowed from the transport owner. Pull
    # the byte copy shared with its checkpoint reader into a solo build.
    transport=Path("vendor/transport/client.lsrk").read_text()
    start=transport.index("fn ses_transport_copy(")
    body.append(transport[start:transport.index("\n\n",start)])
    for name in order:
        f=Path(name)
        if name.startswith("vendor/studio/"):
            shutil.copyfile(f,dest/f.name)
            continue
        if name.startswith("vendor/base/"):
            if mode!="replay":
                latest=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
                assert f.read_bytes()==(latest/f.name).read_bytes()
                print(f,latest.name)
                report.setdefault("base",{})[f.name]=latest.name
            # identity_quote needs the same private base_emit as the session root.
            body.extend(re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),line) for line in f.read_text().splitlines() if not line.startswith("from ") and line!="@export_abi")
            continue
        for line in f.read_text().splitlines():
            if name.startswith("vendor/transport/") and line=="@export_abi": continue
            if line.startswith("from "):
                file,names=line.split(" import ")
                # Archive already inlines the Studio provider in the joined library.
                if file=='from "archive.lsrk"': file='from "board.lsrk"'
                imports.setdefault(file,[]).extend(names.split(", "))
            else:
                body.append(line)
    imports=[f+" import "+", ".join(dict.fromkeys(names)) for f,names in imports.items() if f in ('from "types.lsrk"','from "board.lsrk"','from "inspect_model.lsrk"')]
    return "\n".join(imports+body)+"\n"


