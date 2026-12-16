"""Packed ABI boundary cases, derived from stock archive and selection vectors."""
import json, os, subprocess, sys, tempfile
from pathlib import Path
from cases import flag, literal
from join import join

def batch(name, call, parts, directory=None):
    prefix=call+",edit cuts: cuts.as_mut_slice(),edit dst: dst.as_mut_slice()"
    raw="".join(parts).encode()
    n=len(raw)
    code=f"""
pub fn test_batch_{name}() -> bool:
	var cuts: FixedArray[u32,19]=fixed_new()
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	cuts[0]=91
	dst[0]=93
"""
    if n:
        code+=f"""	if {prefix}.take_mut({n-1}))!=-{n}: return false
	if cuts[0]!=91 or dst[0]!=93: return false
"""
    code+=f"""	if {prefix})!={n} or cuts[0]!={len(parts)}: return false
"""
    offset=0
    for i,arg in enumerate(parts):
        if directory and i==11:
            assert arg==directory
            code+=f"\tif cuts[17]!={offset} or cuts[18]!={offset+len(arg.encode())}: return false\n"
        offset+=len(arg.encode())
        code+=f"\tif cuts[{i+1}]!={offset}: return false\n"
    return code+f"\treturn dst.as_slice().eq_at(0,{literal(raw)})\n"

def tests(data):
    for i,(unit,target,base,mode,directory,argv,library) in enumerate(data["recipes"]):
        call=f"at_distribution_recipe(mode: {mode},target: {literal(target)},base: {literal(base)},unit: {literal(unit)}"
        yield batch(f"recipe_{i}",call,[*argv,library],directory)
    for i,(unit,on,argv) in enumerate(data["links"]):
        for sim in (0,1):
            for built in (0,1):
                target="aarch64-apple-ios"+("-sim" if sim else "")
                call=f"at_{unit}_arguments(enabled: {flag(on)},simulator: {flag(sim)},built: {flag(built)},archive: {literal('dir/é.a')}"
                yield batch(f"link_{i}_{sim}_{built}",call,argv if built else [target,unit] if on else [])
    for i,(_,callback,header,sources) in enumerate(data["choices"]):
        call=f"at_auth_selection(present: {flag(callback is not None)},callback: {literal(callback)}"
        yield batch(f"select_{i}",call,[] if callback is None else [header,*sources,callback])
    yield r"""
pub fn test_batch_guards() -> bool:
	var cuts: FixedArray[u32,19]=fixed_new()
	var dst: FixedArray[u8,512]=fixed_new()
	cuts[0]=91
	dst[0]=93
	if at_distribution_recipe(mode: 1,target: b"",base: b"\xff",unit: b"x",edit cuts: cuts.as_mut_slice(),edit dst: dst.as_mut_slice())!=-1: return false
	if at_auth_selection(present: true,callback: b"\xff",edit cuts: cuts.as_mut_slice(),edit dst: dst.as_mut_slice())!=-1: return false
	if at_delivery_arguments(enabled: true,simulator: true,built: false,archive: b"",edit cuts: cuts.as_mut_slice().take_mut(18),edit dst: dst.as_mut_slice())!=-1: return false
	return cuts[0]==91 and dst[0]==93
"""
    yield batch("empty",'at_delivery_arguments(enabled: true,simulator: false,built: true,archive: b""',[""])
    yield batch("one",'at_delivery_arguments(enabled: true,simulator: false,built: true,archive: b"x"',["x"])

if __name__=="__main__":
    vectors=list(tests(json.loads(Path("oracle/private.json").read_text())))
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
        path=Path(temp)/"batch.lsrk"
        src="".join(vectors)
        laser=os.environ["LASER"]
        if "fast" in sys.argv:
            path.write_text(join()+src.replace("pub fn test_","@export_abi\npub fn test_"))
            wasm=path.with_suffix(".wasm")
            subprocess.run([laser,"build",path,"--release","--lean","--target=wasm32","-o",wasm],check=True,stdout=subprocess.DEVNULL)
            subprocess.run(["node","oracle/wasm.js",wasm,str(len(vectors))],check=True,timeout=10)
        else:
            path.write_text(join()+src)
            result=json.loads(subprocess.check_output([laser,"test",path,"--json"]))
            assert result["ok"] and result["passed"]==len(vectors)
            print(result["passed"])
