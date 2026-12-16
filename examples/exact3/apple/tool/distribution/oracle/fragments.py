"""Compare single, leading, middle and trailing fragments with Rust Debug quotes."""
import json,os,sys,subprocess,tempfile
from pathlib import Path
from cases import literal,flag
from join import join

def tests():
    data=json.loads(Path("oracle/private.json").read_text())
    empty=next(w for raw,w in data["hooks"] if not raw)
    before,after=empty.split('""')
    for i,(raw,want) in enumerate(data["hooks"]):
        n=len(want.encode())
        for j in range(4):
            start=0 if j&1 else len(before.encode())+1
            end=n if j&2 else n-len(after.encode())-1
            call=f"at_auth_fragment(first: {flag(j&1)},last: {flag(j&2)},callback: {literal(raw)},edit span: span.as_mut_slice(),edit dst: dst.as_mut_slice()"
            yield f"""
pub fn test_window_{i}_{j}() -> bool:
	var span: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,{n}]=fixed_new()
	span[0]=31
	if {call}.take_mut({n-1}))!=-{n} or span[0]!=31: return false
	if {call})!={n} or span[0]!={start} or span[1]!={end}: return false
	return dst.as_slice().eq_at(0,{literal(want)})
"""
    yield """
pub fn test_fragment_refusals() -> bool:
	var span: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,1024]=fixed_new()
	if at_auth_fragment(first: true,last: true,callback: b"",edit span: span.as_mut_slice().take_mut(1),edit dst: dst.as_mut_slice())!=-1: return false
	return at_auth_fragment(first: true,last: true,callback: b"\\xff",edit span: span.as_mut_slice(),edit dst: dst.as_mut_slice())==-1
"""

def run(fast,env):
    cases=list(tests())
    with tempfile.TemporaryDirectory(dir=env["TMPDIR"]) as td:
        path=Path(td)/"manifest.lsrk"
        src="".join(cases)
        if fast: src=src.replace("pub fn test_","@export_abi\npub fn test_")
        path.write_text(join()+src)
        if fast:
            wasm=path.with_suffix(".wasm")
            subprocess.run([env["LASER"],"build",path,"--release","--lean","--target=wasm32","-o",wasm],env=env,check=True,stdout=subprocess.DEVNULL)
            subprocess.run(["node","oracle/wasm.js",wasm,str(len(cases))],env=env,check=True,timeout=12)
        else:
            p=subprocess.run([env["LASER"],"test",path,"--json","--pilot-fuel=100000000"],env=env,text=True,capture_output=True)
            if p.returncode: print(p.stdout[-1600:],p.stderr[-600:])
            p.check_returncode()
            report=json.loads(p.stdout)
            assert report["ok"] and report["passed"]==len(cases) and [x["status"] for x in report["entries"]]==["complete"]
    return len(cases)

if __name__=="__main__":
    print(run("fast" in sys.argv,os.environ))
