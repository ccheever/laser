from pathlib import Path
import shutil
import re


def stage(dest,mode,report):
    for text in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert text.read_bytes()==(snapshot/text.name).read_bytes()
            report["base"]=snapshot.name
            print(text.name,"matches base",snapshot.name,flush=True)
        shutil.copyfile(text,dest/text.name)
    shutil.copyfile("../types.lsrk",dest/"types.lsrk")
    for name in ("source_files","source_path","staged","calls","visit","source_index","target_name","targets","compiled","slots","compile_request","candidate","refusal","selected"):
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
    for name in files:
        if not name.startswith("vendor/contract/cli/"):
            continue
        path=Path(name)
        if mode!="replay":
            assert path.read_bytes()==(Path("../..")/path.relative_to("vendor")).read_bytes(),path
        if path.name=="shared.lsrk":
            shutil.copyfile(path,dest/"cli_shared.lsrk")
        else:
            support.append(path)
    # The Debug writer relies on three private helpers. As in session/verify,
    # use their original definitions without pulling in the CSS parser.
    helpers={"writer":["num_byte","num_char"],"position_try":["ks_append"]}
    import runpy
    style=runpy.run_path("oracle/style_support.py")
    pieces=[p.read_text() for p in support]
    # The joined waits module carries a different private num_utf8.
    # Scope the style copy of that private helper to this reader.
    pieces.extend(re.sub(r"\bnum_utf8\b","ses_edit_num_utf8",part) for part in style["load"](dest,mode,files))
    source=re.sub(r"\bnum_utf8\b","ses_edit_num_utf8",source)
    for name in files:
        if name.removeprefix("vendor/").removesuffix(".lsrk") in style["definitions"] or name=="vendor/kernel/style/types.lsrk":
            continue
        if not name.startswith(("vendor/kernel/style/","vendor/num/")):
            continue
        path=Path(name)
        if mode!="replay":
            assert path.read_bytes()==(Path("../..")/path.relative_to("vendor")).read_bytes(),path
        if mode=="joined" and name=="vendor/num/writer.lsrk":
            assert path.read_bytes()==(Path("../waits")/path).read_bytes()
            continue
        if path.stem in helpers:
            for fn in helpers[path.stem]:
                pieces.append(re.search(r"^fn "+fn+r"\(.*(?:\n\t.*)*",path.read_text(),re.M)[0])
        else:
            pieces.append(path.read_text())
    body="\n".join(pieces)
    body=re.sub(r'^from .+$','',body,flags=re.M).replace("@export_abi\n","")
    body=re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),body,flags=re.M)
    source=body+"\n// Session edit implementation\n"+source
    # Collect imports first for independent module compilation.
    lines=source.splitlines()
    return "\n".join([s for s in lines if s.startswith("from ")]+[s for s in lines if not s.startswith("from ")])+"\n"
