import json,os,subprocess,sys,tempfile
from pathlib import Path
from cases import literal
from adapter.manifest import source

def case(i,words,b,expected,result=2,capacity=768):
    code=f"""
pub fn test_auth_data_{i}() -> bool:
	var result: FixedArray[u32,2]=fixed_new()
	var d: FixedArray[u8,{capacity}]=fixed_new()
	var words: FixedArray[u32,{max(len(words),1)}]=fixed_new()
	let b={literal(b)}
"""
    for j,w in enumerate(words):
        if w: code+=f"\twords[{j}]={w}\n"
    code+=f"""	let n=at_distribution_manifest(words: words.as_slice().take({len(words)}),b:,edit result: result.as_mut_slice().take_mut({result}),edit d: d.as_mut_slice())
"""
    if isinstance(expected,int):
        return code+f"\treturn n=={expected}\n"
    if "Err" in expected:
        msg=("!"+expected["Err"]).encode()
        return code+f"\treturn n==-{len(msg)} and d.as_slice().eq_at(0,{literal(msg)})\n"
    if expected["Ok"] is None: return code+"\treturn n==0\n"
    callback=expected["Ok"].encode()
    return code+f"\treturn n==1 and result[1]=={len(callback)} and b.eq_at(result[0],{literal(callback)})\n"

def tests():
    for i,(words,b,answer) in enumerate(json.loads(Path("oracle/fixtures/manifest.json").read_text())):
        yield case(i,words,b,answer)
    root=[0,3,0,0]
    for i,(words,b) in enumerate([([],b""),([0,3,0],b""),(root+[0],b""),([1,3,0,0],b""),
            (root+[0,6,0,0],b""),(root+[2,6,0,0],b""),(root+[1,6,2,0],b"x"),
            (root+[1,6,1,1],b"x"),(root+[1,3,0,1],b"x"),(root+[1,6,1,0],b"\xff"),
            (root+[1,6,0,1],b"\xff"),(root,b"x")]):
        yield case(f"bad_{i}",words,b,-1)
    yield case("short",root,b"",-1,1)
    yield case("diagnostic",root,b"",-4294967295,2,3)

def run(fast,env):
    cases=list(tests())
    with tempfile.TemporaryDirectory(dir=env["TMPDIR"]) as td:
        path=Path(td)/"manifest.lsrk"
        src="".join(cases)
        if fast: src=src.replace("pub fn test_","@export_abi\npub fn test_")
        path.write_text(source()+src)
        if fast:
            wasm=path.with_suffix(".wasm")
            subprocess.run([env["LASER"],"build",path,"--release","--lean","--target=wasm32","-o",wasm],env=env,check=True,stdout=subprocess.DEVNULL)
            subprocess.run(["node","oracle/manifest_wasm.js",wasm,str(len(cases))],env=env,check=True,timeout=12)
        else:
            p=subprocess.run([env["LASER"],"test",path,"--json","--pilot-fuel=100000000"],env=env,text=True,capture_output=True)
            if p.returncode: print(p.stdout[-1600:],p.stderr[-600:])
            p.check_returncode()
            report=json.loads(p.stdout)
            assert report["ok"] and report["passed"]==len(cases) and [x["status"] for x in report["entries"]]==["complete"]
    return len(cases)

if __name__=="__main__":
    print(run("fast" in sys.argv,os.environ))
