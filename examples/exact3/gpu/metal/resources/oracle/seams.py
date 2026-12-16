"""Build group providers against the lead's unchanged declarations."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

def stage(path, name):
    path.mkdir(parents=True,exist_ok=True)
    providers=[Path("../shared.lsrk"), *Path("../shared").glob("*.lsrk"),
               *Path("../native").glob("native_*.lsrk"),
               *(Path(p) for p in Path("join.txt").read_text().splitlines())]
    for p in providers:
        shutil.copyfile(p,path/p.name)
    source=Path(f"oracle/{name}.lsrk").read_text()
    saved=Path(f"oracle/{name}.vectors")
    if saved.exists():
        vectors=saved.read_text().splitlines()
        for i in range(0,len(vectors),10):
            source+=f"\npub fn test_gm_resources_{name}_{i}() -> bool:\n\tfacets fuel\n"
            source+="".join("\tif not "+e+": return false\n" for e in vectors[i:i+10])
            source+="\treturn true\n"
    (path/f"{name}.lsrk").write_text(source)

def rust(path,name):
    src=Path(f"oracle/{name}.rs").read_text()
    metal=Path(os.environ["RUST_TREE"])/"gpu/metal/src"
    if name=="registry":
        from registry import reference
        src=reference(src,metal)
    if name=="tables":
        ref=(metal/"archive.rs").read_text()
        part=ref[ref.index("#[derive(PartialEq, Eq, PartialOrd, Ord)]\npub(super) struct PipelineKey"):ref.index("impl PipelineKey {")]
        src=src.replace("// PIPELINE_KEY",part.replace("pub(super) ",""))
    if name=="effects":
        ref=(metal/"indirect.rs").read_text()
        src=src.replace("// SETUP",ref[ref.index("    enc.setComputePipelineState"):ref.index("    let mut max_indices:")])
        src=src.replace("// DRAW",ref[ref.index("                ffi::compute_set_buffer(&enc, 0"):ref.index("                k += 1;")])
        errors=re.findall(r'\.ok_or\(("[^"]+")\)',ref)
        assert len(errors)==2
        src=src.replace("/* SIZE */",errors[0]).replace("/* ENCODER */",errors[1])
    if name=="flight":
        ref=(metal/"indirect.rs").read_text()
        count=ref[ref.index("fn count_indexed_indirect("):ref.index("fn index_bytes(")]
        helper=Path("oracle/adapter/count.rs").read_text()
        src=src.replace("// COUNT",count).replace("// BOUNDARY",helper[helper.index("#[inline(never)]"):])
    (path/"oracle.rs").write_text(src)

def execute(path,name,run,report=None):
    stage(path,name)
    laser=os.environ["LASER"]
    src=path/("gm_resource_"+name+".lsrk")
    log=run([laser,"build",src,"--release","--lean","--emit-abi",path/"abi","--static-lib",path/"libseam.a"],name+"-build.log")
    rust(path,name)
    run(["rustc","--edition=2024","-O",path/"oracle.rs","-L",path,"-lstatic=seam","-o",path/"rust"],name+"-rust.log")
    observed=run([path/"rust"],name+"-observed.log")
    saved=Path(f"oracle/{name}.vectors")
    if "record" in sys.argv: saved.write_text(observed)
    assert saved.read_text()==observed
    stage(path,name)
    if name=="flight":
        generated={}
        for setting,label in [("yes","checked"),("no","wrapping")]:
            run(["rustc","--edition=2024","-O","-C","overflow-checks="+setting,path/"oracle.rs","-L",path,"-lstatic=seam","-o",path/label],name+"-"+label+"-build.log")
            generated.update(json.loads(run([path/label,label],name+"-"+label+".log")))
    else:
        generated=json.loads(run([path/"rust","2000" if "quick" in sys.argv and report is None else "generated"],name+"-generated.log"))
    suite=path/(name+".lsrk")
    from test_report import completed
    def test(negative=False):
        data=json.loads(run([laser,"test",suite,"--json"],name+"-tests.log",expected_failure=negative))
        completed(data,suite,negative=negative)
        return data["failed" if negative else "passed"]
    n=test()
    wasm=path/(name+".wasm")
    run([laser,"build",suite,"--release","--target=wasm32","--lean","-o",wasm],name+"-build-wasm.log")
    replay=json.loads(run(["node","oracle/wasm.mjs",wasm,str(n)],name+"-wasm.log"))
    assert replay["passed"]==n
    if name=="registry": assert replay["invalidLoans"]>0
    matches=re.search(r"LEAN (\d+)/(\d+)",log)
    if matches is None: matches=re.search(r"(\d+)/(\d+) CheckIr",log)
    approved,total=map(int,matches.groups())
    outcome=dict(passed=n,vectors=len(observed.splitlines()),generated=generated,
                 graph_approved=approved,graph_residual=total-approved)
    print(name,outcome,flush=True)
    if report is None: return
    report["rung1"][name]=dict(approved=approved,residual=total-approved,includes_imports=True)
    r=report["rung2"]
    r["vectors"][name]=outcome["vectors"]
    r["generated"].update(generated)
    r["passed"]+=n
    r["wasm32"]["passed"]+=n
    r["wasm32"]["bytes"]+=wasm.stat().st_size
    r["wasm32"]["invalidLoans"]+=replay["invalidLoans"]
if __name__=="__main__":
    sys.path.insert(0,str(Path("../oracle").resolve()))
    path=Path(os.environ["TMPDIR"])/sys.argv[1]
    if "stage" in sys.argv:
        stage(path,sys.argv[1])
    else:
        def cli(args,log,expected_failure=False):
            result=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (path/log).write_text(result.stdout)
            if bool(result.returncode)!=expected_failure:sys.exit(result.stdout[-1600:])
            return result.stdout
        execute(path,sys.argv[1],cli)
