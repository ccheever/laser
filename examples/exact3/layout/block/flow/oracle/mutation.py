import sys
import json
from pathlib import Path
import lzma
sys.path.extend(["oracle","geometry/oracle"])
from run import tmp,run,laser
from vectors import source

def wasm(program,tag,forced=False,bad=False):
    path=tmp/(tag+".lsrk")
    path.write_text(program)
    out=path.with_suffix(".wasm")
    args=["--force-all-checks"] if forced else []
    r=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*args,"-o",out,"--json"))
    assert r["ok"]
    cases=tmp/"flow.bin"
    if not cases.exists() or tag in ("release","mutate"):
        cases.write_bytes(lzma.decompress(Path("flow/oracle/stock.bin.xz").read_bytes()))
    data=run("node","flow/oracle/test.mjs",out,cases,fail=bad)
    if bad:
        assert b"AssertionError" in data, data
        return True
    return dict(batches=int(data),approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"],size=out.stat().st_size)

if __name__=="__main__":
    print(wasm(source(),"mutate"))

faults={
    "omit dispatch":("if slot==0:","if slot!=0:"),
    "omit positioned":("resolve: lb_flow_positioned_rule","resolve: lb_flow_block_rule"),
    "unknown registration":("if tag==1: return LbAlignmentMode.Registered","if tag==2: return LbAlignmentMode.Registered"),
    "request":("own>LA_ALIGN_SELF_STRETCH","own>=LA_ALIGN_SELF_STRETCH"),
    "inherit":("if own==LA_ALIGN_SELF_AUTO: return items","if own==LA_ALIGN_SELF_AUTO: return own"),
    "safe offset":("j>=4 and spare<0","j>=4 and spare>0"),
    "positioned":("result>=4 and own!=LA_ALIGN_SELF_AUTO","result>=4"),
    "strut":("s.adjoins=s.parent_adjoins and not s.floating","s.adjoins=s.parent_adjoins"),
    "clear":("if bottom>s.y and","if bottom>=s.y and"),
    "orthogonal stretch":("s.set_block=true","s.set_block=false"),
    "intrinsic":("s.has_preferred=true","s.has_preferred=false"),
    "index credit":("s.count-s.indexed>16","s.count-s.indexed>17"),
    "band retry":("s.required>lb_flow_available(s:,m:)","s.required<lb_flow_available(s:,m:)"),
    "RTL":("and s.size<s.edges","and s.size<=s.edges"),
    "feedback":("s.attempts>=s.count*2+3","s.attempts>s.count*2+3"),
    "assumption":("s.action=LB_FLOW_MISSING","s.action=LB_FLOW_DONE"),
    "barrier":("s.collapses and not cleared","s.collapses and cleared"),
    "flow publication":("s.publish=true","s.publish=false"),
    "exports":("s.scan=s.scan+1","s.scan=s.scan+2"),
    "shift error":("s.action=LB_FLOW_ERROR","s.action=LB_FLOW_DONE"),
    "relative":("dst[1]=as_u32(result.point.x)","dst[1]=as_u32(result.point.y)"),
    "wide cursor":("s.cursor=lu_sum(a: s.cursor,b: height,subtract: false)","s.cursor=lu_sum(a: s.cursor,b: height,subtract: true)"),
}

def negative():
    results={}
    base=source()
    for key,(before,after) in faults.items():
        print("mutate",key,flush=True)
        assert base.count(before)==1,(key,base.count(before))
        wasm(base.replace(before,after),"negative",bad=True)
        results[key]=dict(before=before,after=after,refused=True)
    return results
