"""Exercise EXLS row accumulation separately from the Loader's Plan provider."""
import json, os, subprocess, sys, tempfile
from pathlib import Path
from cases import literal
from adapter.provider import source

def tests():
    for i,(rows,answer) in enumerate(json.loads(Path("oracle/fixtures/exls.json").read_text())):
        code=f"""
pub fn test_requests_{i}() -> bool:
    var m: FixedArray[u32,575]=fixed_new()
    var data: FixedArray[u8,1024]=fixed_new()
    var dst: FixedArray[u8,1024]=fixed_new()
"""
        for j,(method,url,headers,body) in enumerate(rows):
            calls=[(0,len(headers),method,url),*((1,0,k,v) for k,v in headers),(2,0,body,"")]
            for op,h,a,b in calls:
                expr=f"at_distribution_receive(op: {op},headers: {h},a: {literal(a)},b: {literal(b)},edit m: m.as_mut_slice(),edit data: data.as_mut_slice())"
                if j==8 or h>16:
                    assert answer is None
                    code+=f"    return not {expr}\n"
                    break
                code+=f"    if not {expr}: return false\n"
        if answer:
            code+=f"""    let n=at_distribution_publish(flags: 3,plan: b"plan",data: data.as_slice(),edit m: m.as_mut_slice(),edit dst: dst.as_mut_slice())
    return n=={len(answer)} and dst.as_slice().eq_at(0,{literal(answer)})
"""
        yield code
    yield """
pub fn test_pending() -> bool:
    var m: FixedArray[u32,575]=fixed_new()
    var d: FixedArray[u8,3]=fixed_new()
    var output: FixedArray[u8,32]=fixed_new()
    if at_distribution_receive(op: 0,headers: 1,a: b"x",b: b"yyy",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if at_distribution_receive(op: 0,headers: 1,a: b"xxxx",b: b"",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if at_distribution_receive(op: 1,headers: 0,a: b"",b: b"",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if not at_distribution_receive(op: 0,headers: 1,a: b"x",b: b"yy",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if at_distribution_receive(op: 2,headers: 0,a: b"",b: b"",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if at_distribution_publish(flags: 0,plan: b"",data: d.as_slice(),edit m: m.as_mut_slice(),edit dst: output.as_mut_slice())!=0: return false
    if not at_distribution_receive(op: 1,headers: 0,a: b"",b: b"",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    if not at_distribution_receive(op: 2,headers: 0,a: b"",b: b"",edit m: m.as_mut_slice(),edit data: d.as_mut_slice()): return false
    return m[1]==1 and m[572]==15 and m[573]==3 and m[574]==0 and d.as_slice().eq_at(0,b"xyy")
"""
    for i,(op,count,pos,at,left,n,other,ok) in enumerate([
        (3,575,4,0,0,0,"",False),(0,574,4,0,0,0,"",False),(0,575,3,0,0,0,"",False),
        (0,575,4,4,0,0,"",False),(0,575,4,0,1,0,"",False),(1,575,568,0,2,1,"",True),
        (1,575,569,0,2,1,"",False),(2,575,570,0,1,7,"",True),(2,575,571,0,1,7,"",False),
        (2,575,570,0,1,8,"",False),(2,575,570,0,1,7,"b",False),(0,575,567,0,0,7,"",True),
        (0,575,568,0,0,7,"",False),(2,575,4,0,0,0,"",False),(0,575,573,0,0,0,"",False)]):
        yield f"""
pub fn test_receive_{i}() -> bool:
    var m: FixedArray[u32,575]=fixed_new()
    var d: FixedArray[u8,3]=fixed_new()
    m[572]={pos}
    m[573]={at}
    m[574]={left}
    m[1]={n}
    return at_distribution_receive(op: {op},headers: 0,a: b"",b: {literal(other)},edit m: m.as_mut_slice().take_mut({count}),edit data: d.as_mut_slice())=={str(ok).lower()}
"""

def run(fast,env):
    cases=list(tests())
    with tempfile.TemporaryDirectory(dir=env["TMPDIR"]) as td:
        path=Path(td)/"requests.lsrk"
        src="".join(cases).replace("\n    ","\n  ")
        if fast: src=src.replace("pub fn test_","@export_abi\npub fn test_")
        path.write_text(source()+src)
        if fast:
            wasm=path.with_suffix(".wasm")
            subprocess.run([env["LASER"],"build",path,"--release","--lean","--target=wasm32","-o",wasm],env=env,check=True,stdout=subprocess.DEVNULL)
            subprocess.run(["node","oracle/wasm.js",wasm,str(len(cases))],env=env,check=True,timeout=8)
        else:
            p=subprocess.run([env["LASER"],"test",path,"--json"],env=env,text=True,capture_output=True)
            if p.returncode: print(p.stdout[-1200:],p.stderr[-600:])
            p.check_returncode()
            report=json.loads(p.stdout)
            assert report["ok"] and report["passed"]==len(cases)
    return len(cases)

if __name__=="__main__":
    print(run("fast" in sys.argv,os.environ))
