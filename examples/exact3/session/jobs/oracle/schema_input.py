from pathlib import Path
import shutil

def schema(dest,mode,report):
    for path in Path("vendor/base").glob("*.lsrk"):
        if path.stem not in ("json","pull","radix"):
            continue
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert path.read_bytes()==(snapshot/path.name).read_bytes(),path
            report.setdefault("base",{})[path.name]=snapshot.name
            print(path.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(path,dest/path.name)
    parts=['from "text.lsrk" import base_compare']
    for f,stop in (("kernel/schema/rom",None),("kernel/schema/common","fn sc_lower("),
                   ("kernel/schema/build/rows","fn sc_row("),("contract/cli/graph/sources","// Counts refer")):
        path=Path("vendor")/(f+".lsrk")
        if mode!="replay":
            assert path.read_bytes()==(Path("../../")/(f+".lsrk")).read_bytes(),path
        s=path.read_text()
        if stop: s=s[:s.index(stop)]
        parts.append(s.replace("@export_abi\n",""))
    parts.append(Path("schema.lsrk").read_text())
    (dest/"jobs_schema.lsrk").write_text("\n".join(parts))
