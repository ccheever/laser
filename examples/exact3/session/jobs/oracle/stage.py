"""The standalone and resident archives compile the same bytes."""
from pathlib import Path
import shutil


def stage(dest,mode,report,legacy=False,owners=True):
    for f in sorted(Path("vendor/base").glob("*.lsrk")):
        if f.stem in ("json","pull","radix"): continue
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snapshot/f.name).read_bytes(),f
            report.setdefault("base",{})[f.name]=snapshot.name
            print(f.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    files=Path("sources.order").read_text().splitlines()
    shutil.copyfile("../types.lsrk", dest/"types.lsrk")
    shared=["verifier","open_worker","work","wait_sender"]
    if not legacy:
        forma(dest,mode)
        shared.extend(["source_path","design","permit"])
    for name in shared:
        shutil.copyfile(Path("../shared", name+".lsrk"), dest/(name+".lsrk"))
    if owners and not legacy:
        import runpy
        runpy.run_path("oracle/schema_input.py")["schema"](dest,mode,report)
        shutil.copyfile("jobs_rows.lsrk",dest/"jobs_rows.lsrk")
    lines="\n".join(Path(f).read_text() for f in files).splitlines()
    return "\n".join(sorted(lines, key=lambda line: not line.startswith("from ")))+"\n"


def forma(dest,mode):
    import re
    root=Path("vendor/forma")
    parts=['from "text.lsrk" import base_validate, base_scalar, base_whitespace',
           'from "number.lsrk" import base_digits']
    # The packet writer and wide metadata editor are not in the name reader.
    for file in ("types","core/name","core/selectors","core/lex","core/conditions",
                 "core/grammar","edit/roles","edit/packet","edit/declarations","edit/wide"):
        path=root/(file+".lsrk")
        if mode!="replay":
            assert path.read_bytes()==(Path("../../forma")/(file+".lsrk")).read_bytes(),path
        code=path.read_text()
        if file=="edit/packet":
            code=code[:code.index("fn forma_edit_bound(")]
        elif file=="edit/wide":
            code=code[:code.index("fn forma_edit_agree(")]
        parts.append(re.sub(r"(?m)^from .*\n","",code).replace("@export_abi\n",""))
    (dest/"jobs_forma.lsrk").write_text("\n".join(parts))
