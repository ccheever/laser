"""Private persistent K sessions. The portable drivers instantiate the same owners locally."""
import os
import json
from pathlib import Path
import re
import shutil

owners={"head":"CeDrawingHead","payload":"CeDrawPayload","ledger":"CeDrawLedger","registry":"CeDrawRegistry"}


def extras():
    return ["actions",*owners]


def stage(folder,name,tests):
    folder.mkdir(exist_ok=True,parents=True)
    file=folder/(name+".lsrk")
    if name=="actions":
        engine=Path(os.environ.get("CE_DRAW_SHARED",".."))
        shutil.copy(engine/"types.lsrk",folder)
        for dep in ["posted","shell","journal_store","hooks"]:
            shutil.copy(engine/"shared"/(dep+".lsrk"),folder)
        body=Path("actions.lsrk").read_text().replace("../shared/","")
    else:
        body=Path("retained",name+".lsrk").read_text()
        for row in re.findall(r'^from "([^"]+)" import',body,re.M):
            shutil.copy(Path("retained",row),folder)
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
        # Two rows, three bytes, one edge and one ticket. Exercise both
        # sides of checked_add by starting two steps short of u64::MAX.
        tight=body.split("owner CeDrawLedger:")[1]
        for cap in (64,3,8,16):
            tight=tight.replace("arena_new(0)",f"arena_new({cap})",1)
        body+="\nowner CeLedgerTight:"+tight.replace("sequence: u64=0","sequence: u64=18446744073709551613")
    if tests and name=="payload":
        body+="\nowner CePayloadTight:"+body.split("owner CeDrawPayload:")[1].replace("arena_new(0)","arena_new(16)")
    if tests and name=="head":
        # A two-element budget makes failed growth observable without OOM.
        body+="\nowner CeDrawingTight:"+body.split("owner CeDrawingHead:")[1].replace("arena_new(0)","arena_new(8)")
    if tests:
        body+="\n"+Path("oracle",name+"_tests.lsrk").read_text().replace("pub fn test_ce_drawing_", "@export_abi\npub fn test_ce_drawing_")
    if tests and name=="ledger":
        body=body.replace("// Insert captured resource trace here.",ledger_vectors())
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
            trace.append(f'if s.issue(ticket:{t},target:b"{" abc"[op]}")!=0: return false')
        else:
            trace.append(f'let _=s.settle(ticket:{t})')
        trace.append('if not s.inspect(drawer:b"chart",again:false,bypass:false,edit result:r.as_mut_slice()): return false')
        trace.append(f'if r[0]!={stamp} or r[1]!={block}: return false')
        trace.append(f'if s.drain(edit dst:dst.as_mut_slice())!={mask.bit_count()}: return false')
        for index,name in enumerate(i for i in [1,2] if mask&i):
            trace.append(f'if dst[{index}]!={name}: return false')
    assert trace
    return "\n\t".join(trace)
