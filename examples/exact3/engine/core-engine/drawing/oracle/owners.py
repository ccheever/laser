"""Private persistent K sessions. The portable drivers instantiate the same owners locally."""
import os
import json
from pathlib import Path
import re
import shutil

owners={"head":"CeDrawingHead","payload":"CeDrawPayload","ledger":"CeDrawLedger","registry":"CeDrawRegistry","roster":"CeDrawRoster"}


def extras():
    return ["actions",*owners]


def stage(folder,name,tests):
    folder.mkdir(exist_ok=True,parents=True)
    file=folder/(name+".lsrk")
    engine=Path(os.environ.get("CE_DRAW_SHARED","..")).resolve()
    if name=="actions":
        import subprocess
        publication=subprocess.check_output(["python3","-B","-c","import sys; sys.path.insert(0,'oracle'); import publication_link; print(publication_link.sibling())"],cwd=engine,text=True)
        (folder/"publication.lsrk").write_text(publication)
        shutil.copy(engine/"types.lsrk",folder)
        for dep in ["posted","shell","journal_store","hooks","services"]:
            shutil.copy(engine/"shared"/(dep+".lsrk"),folder)
        body=Path("actions.lsrk").read_text().replace("../shared/","")
    else:
        body=Path("retained",name+".lsrk").read_text()
        for row in re.findall(r'^from "([^"]+)" import',body,re.M):
            if row=="types.lsrk":
                shutil.copy(engine/row,folder)
            elif row=="canvas_store.lsrk":
                shutil.copy(engine/"shared"/row,folder)
            else:
                shutil.copy(Path("retained",row),folder)
    if not tests and 'from "canvas_store.lsrk"' in body:
        # --owner accepts only records in dependencies. Join the imported
        # routines privately in scratch, using the published declarations.
        canvas=folder/"canvas_store.lsrk"
        shared=canvas.read_text()
        rows=re.findall(r'^pub record .*:\n(?:\t.*\n)+',shared,re.M)
        assert len(rows)==2
        canvas.write_text('from "types.lsrk" import CeSpan\n\n'+"\n".join(rows))
        code=""
        if name=="head":
            code=shared[shared.index("pub fn ce_scene_retain"):]
        elif name in ("ledger","roster"):
            code=shared[shared.index("fn ce_canvas_compare"):shared.index("pub record CeSurfaceInputs")]
        body=re.sub(r'^from "canvas_store.lsrk" import (.*)\n',
                    lambda m: ('from "canvas_store.lsrk" import '+m[1].split(",")[0]+'\n') if m[1].startswith("Ce") else "",body,flags=re.M)
        imports,methods=body.split("\n\n",1)
        body=imports+"\n\n"+code.replace("pub fn ","fn ")+"\n"+methods
    if name=="registry":
        # Only the two retained buffers change representation. Layout
        # and live keys are still borrowed slices. Use the same kernels.
        kernels=Path("draw_records.lsrk").read_text().replace("@export_abi\n","")
        for field in ("q","retired"):
            kernels=kernels.replace(field+": Slice[u64]",field+": Arena[u64]")
        if tests:
            methods=body.split("owner CeDrawRegistry:")[1]
            body+="\nowner CeRegTight:"+methods.replace("arena_new(0)","arena_new(328)",1).replace("arena_new(0)","arena_new(8)")
            # Inspect the logical arena length after a refused partial row.
            body+="\n\tfn storage() -> u32:\n\t\treturn q.len\n"
            body+="\nowner CeRegTiny:"+methods.split("fn reg_observe")[0].replace("arena_new(0)","arena_new(120)")
        body=kernels+"\n"+body
    if tests and name=="ledger":
        # Two rows, three bytes, one edge, one ticket and three spans. Exercise both
        # sides of checked_add by starting two steps short of u64::MAX.
        tight=body.split("owner CeDrawLedger:")[1]
        body+="\nowner CeBucketsTight:"+tight.replace("buckets: Arena[u32]=arena_new(0)","buckets: Arena[u32]=arena_new(32)")
        for cap in (48,3,8,16,24):
            tight=tight.replace("arena_new(0)",f"arena_new({cap})",1)
        body+="\nowner CeLedgerTight:"+tight.replace("sequence: u64=0","sequence: u64=18446744073709551613")
    if tests and name=="payload":
        methods=body.split("owner CeDrawPayload:")[1]
        body+="\nowner CePayloadTight:"+methods.replace("arena_new(0)","arena_new(16)")
        # Exactly one CeSurfaceInputs fits. Do not allocate a spare slot.
        body+="\nowner CeInputsTight:"+methods.replace("inputs: Arena[CeSurfaceInputs]=arena_new(0)","inputs: Arena[CeSurfaceInputs]=arena_new(24)")
        body+="\n"+Path("oracle/input_capacity.lsrk").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    if tests and name=="roster":
        body+="\nowner CeRosterTight:"+body.split("owner CeDrawRoster:")[1].replace("ids: Arena[u32]=arena_new(0)","ids: Arena[u32]=arena_new(4)")
    if tests and name=="head":
        methods=body.split("owner CeDrawingHead:")[1]
        tiny=methods.replace("arena_new(0)","arena_new(8)",1)
        body+="\nowner CeDrawingTiny:"+tiny
        # A two-element budget makes failed growth observable without OOM.
        body+="\nowner CeDrawingTight:"+methods.replace("nodes: Arena[u32]=arena_new(0)","nodes: Arena[u32]=arena_new(8)")
    if tests:
        body+="\n"+Path("oracle",name+"_tests.lsrk").read_text().replace("pub fn test_ce_drawing_", "@export_abi\npub fn test_ce_drawing_")
    if tests and name=="ledger":
        body=body.replace("// Insert captured resource trace here.",ledger_vectors()).replace("// Insert captured read probes here.",probe_vectors())
    file.write_text(body)
    return file


def build(work,abi,run,laser):
    result={}
    for name in extras():
        path=stage(work/("owner_"+name),name,False)
        flags=["--target=native64"] if name=="actions" else ["--owner",owners[name]]
        cmd=[laser,"build",path,"--release","--lean",*flags,"--emit-abi",abi,"--static-lib",abi/("lib"+name+".a")]
        stats=json.loads(run([laser,"verify",path,"--lean","--json"]))
        assert stats["lean_certify_ok"] and stats["ok"]
        approved=stats["lean_approved_sites"]
        out=run(cmd)
        driver=stage(work/("portable_"+name),name,True)
        tested=run([laser,"test",driver])
        passed=tested
        wasm=driver.with_suffix(".wasm")
        run([laser,"build",driver,"--lean","--release","--target=wasm32","-o",wasm])
        count=int(run(["node","oracle/wasm.js",wasm]))
        assert count==passed and count>0
        result[name]=dict(approved=approved,residual=stats["lean_total_sites"]-approved,command="laser build "+path.name+" --release --lean "+" ".join(flags),
                          tests="laser test "+driver.name,passed=passed,wasm=count)
        print(name,passed,count,flush=True)
    return result
def ledger_vectors():
    trace=[]
    for row in Path("oracle/vectors.txt").read_text().splitlines():
        if not row.startswith("resource "): continue
        op,t,stamp,block,mask=map(int,row.split()[1:])
        if op:
            trace.append(f'if s.issue(ticket:{t},target:{op})!=0: return false')
        else:
            trace.append(f'let _=s.settle(ticket:{t})')
        trace.append('if not s.inspect(drawer:4,again:false,bypass:false,edit result:r.as_mut_slice()): return false')
        trace.append(f'if r[0]!={stamp} or r[1]!={block}: return false')
        trace.append(f'if s.drain(edit dst:dst.as_mut_slice())!={bin(mask).count("1")}: return false')
        for index,name in enumerate(i for i in [1,2] if mask&i):
            trace.append(f'if dst[{index}]!={name}: return false')
    assert trace
    return "\n\t".join(trace)


def probe_vectors():
    trace=[]
    for row in Path("oracle/probes.txt").read_text().splitlines():
        _,again,bypass,stamp,block,reads=row.split()
        trace.append(f'if not s.inspect(drawer:2,again:{again},bypass:{bypass},edit result:r.as_mut_slice()): return false')
        trace.append(f'if r[0]!={stamp} or r[1]!={block} or r[2]!={reads}: return false')
    return "\n\t".join(trace)
