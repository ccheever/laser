"""Differential table checks, with complete comparisons on two physical targets."""
from pathlib import Path
import hashlib,json,shutil,sys
sys.path.insert(0,"oracle")
from laser_tests import complete
from check import build,crate,root,laser,rust,evidence,run,wasm_linker
from harvest import harvest,codec_vectors
from join import library

oracle=Path("mesh/oracle")
recorded=oracle/"tables.txt"

probes=oracle/"features.txt"
codec=oracle/"codec.hex"

def instrument(body):
    return body+"\n"+(oracle/"features.lsrk").read_text()+"\n"+(oracle/"codec.lsrk").read_text()

def cases(body):
    feature=iter(probes.read_text().splitlines())
    code=[instrument(body),(oracle/"replay.lsrk").read_text()]
    # Keep the small stack frame for common cases. The tree corpus has
    # larger tables and still compares every stored word on all arms.
    large=code[1].split("pub fn test_p3_mt_unpublished")[0]
    large=large.replace("p3_mt_case","p3_mt_large").replace("u32, 128]","u32, 2410]")
    code.append(large.replace("u32, 640]","u32, 18064]").replace("u32, 96]","u32, 3072]"))
    n=0
    for i,line in enumerate(recorded.read_text().splitlines()):
        tag,nv,nt,status,*words=line.split()
        v,t=int(nv),int(nt)
        if status=="0": words.extend(next(feature).split()[1:])
        size="large" if t>16 or 2+3*(v+t)>128 or 12+4*v+33*t>640 else "case"
        data=[int(status),v,t]+[int(x,16) for x in words]
        raw=b"".join(x.to_bytes(4,"little") for x in data)
        text="".join(f"\\x{x:02x}" for x in raw)
        code.append(f'pub fn test_p3_mt_{tag}_{i}() -> bool:\n\tfacets fuel\n\treturn p3_mt_{size}(b"{text}")')
        n+=1
    records=codec.read_text().splitlines()
    for i,line in enumerate(records):
        text="".join(f"\\x{x:02x}" for x in bytes.fromhex(line))
        code.append(f'pub fn test_p3_codec_{i}() -> bool:\n\tfacets fuel\n\treturn p3_check_codec(data: b"{text}", header: {int(i==0)})==0')
    (build/"cases.lsrk").write_text("\n".join(code))
    result=complete(json.loads(run(laser,"test","cases.lsrk","--native-timeout-ms","3600000","--json")),"cases.lsrk")
    assert result["passed"]==n+1+len(records) and result["failed"]==0
    print("three arms",n,"tables and one capacity test, codec",len(records),flush=True)
    evidence["three_arm_tests"]=result["passed"]
    evidence["codec_tests"]=len(records)

def wasm(body,mutant=False):
    name="mutant" if mutant else "probe"
    (build/(name+".lsrk")).write_text(instrument(body))
    profile="--dev" if mutant else "--release"
    run(laser,"build",name+".lsrk","--target=wasm32",profile,"--lean","-o",name+".wasm")
    return run("node",root/oracle/"replay.mjs",recorded.resolve(),probes.resolve(),name+".wasm",codec.resolve(),reject=mutant)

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

def generated():
    args=rust()
    data=next(dep for dep in rust(True) if str(dep).startswith("exact_game_data="))
    shutil.copyfile(oracle/"generate.rs",build/"generate.rs")
    run(*args,"--extern",data,"--extern","mesh_bridge=libmesh_bridge.rlib","generate.rs","-o","generate")
    totals=json.loads(run("./generate"))
    assert sum(totals)>=1_000_000 and min(totals)>0
    evidence["generated"]=dict(zip(("accepted","end","invalid_count","invalid_mesh"),totals))
    print("generated",evidence["generated"],flush=True)

def projection():
    # Extract just the pinned field layouts and read-only accessors. The
    # production adapter is the only implementation of seal in this binary.
    src=(crate/"src/geometry/mesh.rs").read_text()
    types=src[src.index("const END"):src.index("impl Data for TriMesh3D")]
    types=types.replace("pub struct TriMesh3D {","pub struct TriMesh3D {\n    pub(super) store: Vec<u32>,")
    access=(oracle/"adapter/access.rs").read_text()
    dump=(oracle/"dump.rs").read_text().split("\nimpl TriMesh3D {",2)
    adapter=(oracle/"adapter/seal.rs").read_text()
    evidence["adapter_sha256"]=hashlib.sha256(adapter.encode()).hexdigest()
    args=rust()
    data=next(dep for dep in rust(True) if str(dep).startswith("exact_game_data="))
    args.extend(["--extern",data])
    for skip in (False,True):
        entry="        let n = u32::try_from(vertices.len())"
        assert adapter.count(entry)==1
        seed='        return Err(StepError::Invalid("skipped K"));\n' if skip else ""
        source="\n".join(["mod projection {","use exact_game_math::Vec3 as V;",
                "use exact_game_physics_3d::StepError; use exact_game_data::Data;",types,access,
                "impl TriMesh3D {"+dump[1],adapter.replace(entry,seed+entry),
                (oracle/"project.rs").read_text(),"}","fn main() { projection::check() }"])
        name="bypass" if skip else "project"
        (build/(name+".rs")).write_text(source)
        run(*args,"--extern","mesh_bridge=libmesh_bridge.rlib",name+".rs","-o",name)
        run("./"+name,reject=skip)
    evidence["rejected_adapter_bypass"]=True
    # Reuse exactly the byte generator and assertions of the stock reader.
    driver=(oracle/"codec.rs").read_text().replace("use exact_game_physics_3d::TriMesh3D;","")
    driver=driver.replace("fn main()","pub fn check_codec()")
    source="\n".join(["mod projection {","use exact_game_physics_3d::StepError;",
            types,adapter,driver,"}","fn main() { projection::check_codec() }"])
    bypasses=[]
    for name,seed in [("",""),("shape","exact_game_data::Shape::Bool"),("encode","()"),
                      ("decode","Err(exact_game_data::DecodeError::End{at:r.position()})")]:
        tested=source
        if name=="encode":
            tested=source.replace("assert_eq!(saved.as_bytes(), &bytes[3..reader.position()]);",
                "if saved.as_bytes()!=&bytes[3..reader.position()]{emit(&[]);return;}")
        if name:
            pos=tested.index("{",tested.index("fn "+name+"("))+1
            tested=tested[:pos]+"return "+seed+";"+tested[pos:]
        (build/"trait.rs").write_text(tested)
        run(*args,"--extern","mesh_bridge=libmesh_bridge.rlib","trait.rs","-o","trait")
        observed=run("./trait")
        assert (observed==codec.read_text())==(name==""),name
        if name: bypasses.append(name)
    evidence["trait_bypasses"]=bypasses

def seeds(body):
    refused=[]
    survivors=[]
    for line in (oracle/"mutations.tsv").read_text().splitlines():
        name,old,new=line.split("\t")
        assert body.count(old)==1,old
        try:
            wasm(body.replace(old,new),mutant=True)
        except RuntimeError:
            if evidence["commands"][-1]["exit"]!=0:
                raise
            survivors.append(name)
            print("SURVIVED",name,flush=True)
            continue
        refused.append(name)
        print("refused",name,flush=True)
    assert not survivors,survivors
    return refused

def main():
    if sys.argv[1:]==["bench"]:
        from mesh_bench import bench
        return bench()
    if sys.argv[1:]==["sweep"]:
        from audit import audit
        return audit(update=True)
    body=library(groups=("mesh",))
    probes_body=library(extra=(oracle/"features.lsrk").read_text(),groups=("mesh",))
    if sys.argv[1:]==["cases"]:
        cases(probes_body)
        return
    wasm_linker()
    assert sys.argv[1:] in ([],["audit"],["integrated"],["verify"],["seeds"])
    if sys.argv[1:]==["seeds"]:
        evidence["sha256"]=hashlib.sha256(body.encode()).hexdigest()
        mutations(probes_body,True)
        return
    (build/"mesh.lsrk").write_text(body)
    result=json.loads(wasm(probes_body))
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
    projection()
    generated()
    cases(probes_body)
    actual,features=harvest(build,crate,rust,run)
    assert actual==recorded.read_text() and features==probes.read_text()
    evidence["features_sha256"]=hashlib.sha256(features.encode()).hexdigest()
    evidence["tables_sha256"]=hashlib.sha256(actual.encode()).hexdigest()
    payload=codec_vectors(build,rust,run)
    assert payload==codec.read_text()
    evidence["codec_sha256"]=hashlib.sha256(payload.encode()).hexdigest()
    Path("mesh/verification.json").write_text(json.dumps(dict(evidence,mode="verify"),indent=2)+"\n")
    if sys.argv[1:]==["verify"]:
        return
    mutations(probes_body,False)
    from contacts import parity
    from full import compile_join,compare,suites,sha
    from transport import verify,generated as check_stream
    from audit import audit
    from controls import compile_observers,check
    verify()
    parity()
    compile_join()
    check_stream()
    assert evidence["stream_generated"]==evidence["generated"]
    report=compare(suites(False),suites(True))
    compile_observers()
    check()
    audit()
    evidence["integration_sha256"]=sha(Path("mesh/integration.json"))
    evidence["integrated"]={name:row["totals"] for name,row in report["adapted"].items() if name!="recorded"}
    evidence["failures"]=[name for name,_ in report["adapted"]["3d"]["failures"]]
    evidence["integration_commands"]=dict(stock=[],adapted=[])
    for side,cmds in evidence["integration_commands"].items():
        for name,row in report[side].items():
            if name!="recorded":cmds.extend(row["commands"])
    evidence["stock_failures"]=[name for name,_ in report["stock"]["3d"]["failures"]]
    assert sorted(evidence["failures"])==sorted(evidence["stock_failures"])
    Path("mesh/evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if evidence["failures"]:
        print("Matched stock failures. No new failures.",evidence["failures"],flush=True)


def mutations(probes_body,force):
    from seed_cache import check_seeds
    cache=Path("mesh/seeds.json")
    if cache.exists() and (force or json.loads(cache.read_bytes())["compiler"]!=evidence["compiler"]):
        cache.unlink()
    evidence["rejected"]=check_seeds(Path("mesh"),probes_body,evidence,lambda:seeds(probes_body))


if __name__=="__main__":main()
