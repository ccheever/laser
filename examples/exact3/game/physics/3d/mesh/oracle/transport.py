"""The mesh ABI extension uses the shared declarations from the provider join."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys

if "KMUTATE_ROOT" in os.environ:
    os.environ["P3_BUILD"]=os.environ["KMUTATE_ROOT"]
sys.path.insert(0,"oracle")
from check import build, evidence, laser, run, wasm_linker
from exchange import joined as providers_join
from laser_tests import complete

folder=Path("mesh/oracle")
production=Path("mesh/transfer.lsrk")


def joined(extra="", path=production):
    src=path.read_text()
    code=providers_join(extra+src)
    from overlay import cut,replace
    # Select the mesh consumer in the provider join. Leave the provider
    # sources and the lead's stand-alone geometry join untouched.
    code=cut(code,"fn p3_shadow_meets(","fn p3_geo_triangle(","")
    code=replace(code,"if p3_shadow_meets(","if p3_mesh_shadow_meets(")
    start=code.index("\tfor j in 0..<3:",code.index("fn p3_scan_axes("))
    end=code.index("\tfor j in 0..<3:",start+1)
    assert code[start:end].count("lateral: true")==4
    code=code[:start]+"\tcount=p3_mesh_shadows(t:, n:, other:, points:, cover: false, reverse:, size: count, edit axes:)\n"+code[end:]
    start=code.index("\tlet node=p3_query_node(",code.index("fn p3_query_parts("))
    end=code.index("\treturn visit",start)+len("\treturn visit")
    code=code[:start]+"\treturn p3_mesh_part(p3_mesh_next_leaf(frame: basis, s:, area:, start:))"+code[end:]
    assert code.count("p3_mesh_admits(s:, m:")==4
    code=code.replace("p3_mesh_admits(s:, m:", "p3_mesh_contact_admits(s:, m:")
    for module,names in re.findall(r'(?m)^from "(\w+.lsrk)" import (.+)',src):
        source=(Path("shared")/module).read_text()
        if module=="visitors.lsrk":
            code+="\n"+re.sub(r"(?m)^pub (?=fn [^\n]+Arena\[)", "", source)
        for name in names.split(", "):
            assert re.search(r"^pub (fn|record) "+name+r"\b",source,re.M),name
            assert re.search(r"^(?:pub )?(?:fn|record) "+name+r"\b",code,re.M),name
    return code+"\n"+re.sub(r"(?m)^from .*\n","",src)


def module(path=production):
    tests=(folder/"exchange/transfer.lsrk").read_text()
    features=(folder/"features.lsrk").read_text()
    code=joined(features+tests,path)+"\n"+features+"\n"+tests
    # Keep just the call tree needed by the transfer cases.
    code=code.replace("@export_abi\n","")
    pattern=r"(?m)^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*"
    # Run the same body with p3_shape_append refusing the first push.
    directory,=[m[0] for m in re.finditer(pattern,code) if m[1]=="p3_mesh_directory"]
    code+="\n"+directory.replace("p3_mesh_directory","p3_mt_full").replace("p3_shape_append","p3_mt_refuse")
    fns={m[1]:m[0] for m in re.finditer(pattern,code)}
    exports={"p3_mesh_directory","p3_mt_transfer","p3_mt_transport_tests"}
    needed=exports.copy()
    while more:=(set(re.findall(r"\b\w+\b","".join(fns[n] for n in needed)))&fns.keys())-needed:
        needed.update(more)
    def keep(m):
        if m[1] not in needed:return ""
        return ("@export_abi\n" if m[1] in exports else "")+m[0]
    return re.sub(pattern,keep,code)


def vectors():
    features=iter((folder/"features.txt").read_text().splitlines())
    for i,line in enumerate((folder/"tables.txt").read_text().splitlines()):
        tag,n,t,status,*words=line.split()
        if int(status):continue
        n,t=int(n),int(t)
        table=words[3*(n+t):-t]
        data=[len(table),*[int(x,16) for x in table+next(features).split()[1:]]]
        yield tag+"_"+str(i),b"".join(w.to_bytes(4,"little") for w in data)
    assert next(features,None) is None


def verify(path=production,fast=False,mutant=False):
    wasm_linker()
    code=module(path)
    cases=list(vectors())
    (build/"transfer_join.lsrk").write_text(code)
    run(laser,"build","transfer_join.lsrk","--dev" if mutant else "--release","--lean","--target=wasm32","-o","transfer.wasm")
    run("node","--input-type=module","-e","""
import {readFileSync} from "node:fs";
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("transfer.wasm"));
const ptr=w.memory.grow(1)*65536;
if(w.laser_p3_mt_transport_tests(ptr)!==0 || new Uint32Array(w.memory.buffer,ptr,1)[0]!==0)
    throw Error("transfer preconditions failed "+new Uint32Array(w.memory.buffer,ptr,1)[0]);
// A valid, empty shape directory has three words and zero view rows.
new Uint32Array(w.memory.buffer,ptr,8).set([ptr+20,3,ptr+32,0,0,0,0,3]);
if(w.laser_p3_mesh_directory(ptr,ptr+8,ptr+16)!==0 || new Uint8Array(w.memory.buffer,ptr+16,1)[0]!==1)
    throw Error("empty directory refused");
""")
    (build/"transfer.txt").write_text("".join(f"{tag} {raw.hex()}\n" for tag,raw in cases))
    total=int(run("node",(folder/"transfer.mjs").resolve(),"transfer.wasm","transfer.txt","p3_mt_transfer"))
    assert total==len(cases)
    if fast:return
    tests=[code,"""
fn p3_mt_native_record(data: Slice[u8]) -> u32:
	facets fuel
	var words: FixedArray[u32, 18064]=fixed_new()
	let len=data.read_u32_le(0)
	for i in 0..<len: words[i]=data.read_u32_le(4+4*i)
	return p3_mt_transfer(s: words.as_slice().take(len), data: data.tail(4+4*len))
"""]
    for tag,raw in cases:
        value="".join(f"\\x{x:02x}" for x in raw)
        tests.append(f'pub fn test_p3_mt_row_{tag}() -> bool:\n\tfacets fuel\n\treturn p3_mt_native_record(b"{value}")==0')
    (build/"transfer_cases.lsrk").write_text("\n".join(tests))
    report=complete(json.loads(run(laser,"test","transfer_cases.lsrk","--native-timeout-ms","3600000","--json")),"transfer_cases.lsrk")
    assert report["passed"]==len(cases)+5
    evidence["transfer"]=dict(sha256=hashlib.sha256(code.encode()).hexdigest(),
                              vectors=total,tests=report["passed"])
    print("Typed directory, topology, visits and streaming",evidence["transfer"],flush=True)



def generated(count=1_000_000):
    from check import rust
    from overlay import native_mesh
    args=rust()
    data=next(dep for dep in rust(True) if str(dep).startswith("exact_game_data="))
    code="""mod projected {
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::StepError;
use exact_game_data::{Data,Shared};
""" + native_mesh() + "\n}\n" + (folder/"generate.rs").read_text().replace("use mesh_bridge as k;", "use group_bridge as k;")
    (build/"check_stream.rs").write_text(code)
    run(*args,"--cfg","transport","--extern",data,
        "--extern","group_bridge=libgroup_bridge.rlib","check_stream.rs","-o","check_stream")
    totals=json.loads(run("./check_stream",str(count)))
    assert sum(totals)==count+63 and min(totals)>0
    evidence["stream_fragment_cases"]=275
    evidence["stream_generated"]=dict(zip(("accepted","end","invalid_count","invalid_mesh"),totals))
    print("Stream comparison",evidence["stream_generated"],flush=True)
    run("rustc","--edition=2021","-O","--extern","group_bridge=libgroup_bridge.rlib",
        (folder/"zero.rs").resolve(),"-o","mesh_float")
    evidence["native_extrema"]=int(run("./mesh_float"))
    print("Native extrema comparisons",evidence["native_extrema"],flush=True)

if __name__=="__main__":
    if "sample" in sys.argv:
        generated(2048)
    elif "KMUTATE_ROOT" in os.environ:
        work=Path(os.environ["KMUTATE_ROOT"])
        assert build==work.resolve()
        verify(work/production.name,"fast" in sys.argv,True)
    else:
        verify(fast="fast" in sys.argv)
