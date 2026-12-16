from pathlib import Path
import shutil
import re


def stage(dest,mode,report):
    for text in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert text.read_bytes()==(snapshot/text.name).read_bytes()
            report["base"]=snapshot.name
        shutil.copyfile(text,dest/text.name)
    for name in ("source_path","staged","calls","visit"):
        provider=Path("../shared",name+".lsrk")
        shutil.copyfile(provider,dest/provider.name)
    files=Path("sources.order").read_text().splitlines()
    source="\n".join(Path(f).read_text() for f in files if not f.startswith("vendor/"))
    # Plan certifies reader calls to base_validate within one module.
    # The joined waits module already carries this exact decoder.
    plan=[Path(f) for f in files if f.startswith("vendor/plan/")]
    for path in plan:
        if mode!="replay":
            assert path.read_bytes()==(Path("../..")/path.relative_to("vendor")).read_bytes(),path
        if mode=="joined":
            assert path.read_bytes()==(Path("../waits/vendor/plan")/path.name).read_bytes(),path
    syntax=[Path(f) for f in files if f.startswith("vendor/contract/syntax/")]
    for path in syntax:
        if mode!="replay":
            assert path.read_bytes()==(Path("../..")/path.relative_to("vendor")).read_bytes(),path
    if mode=="joined":
        support=[]
        for path in syntax:
            if path.stem in ("literals","rows","cook","lexer"):
                support.append(path)
                continue
            peer=Path("../checks")/path if path.stem!="lex_raw" else Path("../waits/vendor/syntax/lex_raw.lsrk")
            assert path.read_bytes()==peer.read_bytes(),path
    else:
        support=[Path(f) for f in files if f.startswith("vendor/base/")]+plan+syntax
        source="\n".join(l for l in source.splitlines() if not l.startswith(('from "text.lsrk"','from "number.lsrk"')))
    body="\n".join(p.read_text() for p in support)
    body=re.sub(r'^from .+$','',body,flags=re.M).replace("@export_abi\n","")
    body=re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),body,flags=re.M)
    source=body+"\n// Session edit implementation\n"+source
    # Collect imports first for independent module compilation.
    lines=source.splitlines()
    return "\n".join([s for s in lines if s.startswith("from ")]+[s for s in lines if not s.startswith("from ")])+"\n"
