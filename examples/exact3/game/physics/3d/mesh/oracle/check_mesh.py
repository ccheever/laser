"""Differential table checks, with complete comparisons on two physical targets."""
from pathlib import Path
import hashlib,json,shutil,sys
sys.path.insert(0,"oracle")
from check import build,crate,root,laser,rust,evidence,run,wasm_linker
from harvest import harvest
from join import library

oracle=Path("mesh/oracle")
recorded=oracle/"tables.txt"

def cases(body):
    code=[body,(oracle/"replay.lsrk").read_text()]
    n=0
    for i,line in enumerate(recorded.read_text().splitlines()):
        tag,nv,nt,status,*words=line.split()
        v,t=int(nv),int(nt)
        if t>16 or 2+3*(v+t)>128 or 12+4*v+33*t>640:
            continue
        data=[int(status),v,t]+[int(x,16) for x in words]
        raw=b"".join(x.to_bytes(4,"little") for x in data)
        text="".join(f"\\x{x:02x}" for x in raw)
        code.append(f'pub fn test_p3_mt_{tag}_{i}() -> bool:\n\tfacets fuel\n\treturn p3_mt_case(b"{text}")')
        n+=1
    (build/"cases.lsrk").write_text("\n".join(code))
    result=json.loads(run(laser,"test","cases.lsrk","--json"))
    assert result["passed"]==n+1 and result["failed"]==0
    print("three arms",n,"tables and one capacity test",flush=True)
    evidence["three_arm_tests"]=n+1

def wasm(body,mutant=False):
    (build/"mesh.lsrk").write_text(body)
    profile="--dev" if mutant else "--release"
    run(laser,"build","mesh.lsrk","--target=wasm32",profile,"--lean","-o","mesh.wasm")
    return run("node",root/oracle/"replay.mjs",recorded.resolve(),reject=mutant)

def native():
    run(laser,"build","mesh.lsrk","--release","--lean","--emit-abi","abi")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","abi/mesh.c","-o","mesh.o")
    run("ar","rcs","libmesh.a","mesh.o")
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=mesh_bridge","abi/mesh.rs",
        "-L.","-lstatic=mesh","-o","libmesh_bridge.rlib")
    shutil.copyfile(recorded,build/"tables.txt")
    shutil.copyfile(oracle/"forward.rs",build/"forward.rs")
    run("rustc","--edition=2021","-O","--extern","mesh_bridge=libmesh_bridge.rlib","forward.rs","-o","forward")
    return int(run("./forward"))

def seeds(body):
    refused=[]
    for line in (oracle/"mutations.tsv").read_text().splitlines():
        name,old,new=line.split("\t")
        assert body.count(old)==1,old
        wasm(body.replace(old,new),mutant=True)
        refused.append(name)
        print("refused",name,flush=True)
    return refused

def main():
    body=library(groups=("mesh",))
    if sys.argv[1:]==["cases"]:
        cases(body)
        return
    wasm_linker()
    if sys.argv[1:]==["seeds"]:
        seeds(body)
        return
    assert sys.argv[1:] in ([],["audit"],["integrated"])
    result=json.loads(wasm(body))
    print(result,flush=True)
    if sys.argv[1:]==["audit"]: return
    evidence["wasm"]=result
    evidence["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    for arch in ("native64","wasm32"):
        p=json.loads(run(laser,"verify","mesh.lsrk","--target="+arch,"--lean","--json"))
        assert p["ok"] and p["lean_certify_ok"]
        n=p["lean_approved_sites"]
        evidence[arch]=dict(approved=n,residual=p["lean_total_sites"]-n)
    evidence["native_tables"]=native()
    assert evidence["native_tables"]==result["tables"]
    cases(body)
    actual=harvest(build,crate,rust,run)
    assert actual==recorded.read_text()
    evidence["tables_sha256"]=hashlib.sha256(actual.encode()).hexdigest()
    evidence["rejected"]=seeds(body)
    if sys.argv[1:]==["integrated"]:
        from integrate import execute
        evidence["integration"]=execute(crate.parents[1],build)
    Path("mesh/evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if any(item["exit"] for item in evidence.get("integration",{}).values()):
        raise SystemExit(1)

if __name__=="__main__":main()
