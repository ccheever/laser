"""Exercise adapter bypasses with the actual query tests and a clean control."""
import json,re,shutil,sys
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,crate,evidence,run,rust

def query_controls():
    work=build/"query-controls"
    if work.exists(): shutil.rmtree(work)
    src=work/"3d/src"
    shutil.copytree(build/"integrated/game/physics/3d/src",src)
    shutil.copyfile(build/"stock-client.rs",src/"geometry/query_shapes.rs")
    for dep in ("core","sources","hulls"):
        (work/dep).symlink_to(crate.parent/dep,target_is_directory=True)
    # One independent early return per adapter entry. Do not install
    # any fault in the Cargo workspace or in the test modules.
    forced={
        "read":'Err(StepError::Invalid("missing geometry"))',
        "cast_shape":'Err(StepError::Invalid("convex query shape"))',
        "query_checked":'Err(StepError::Invalid("query shape bounds"))',
        "query_core":'Convex::rounded(Vec::new(),0.)',
        "query_leaves":"()",
        "query_parts":"()",
    }
    for method,reply in forced.items():
        p=src/"geometry"/("mod.rs" if method=="read" else "query_shapes.rs")
        text=p.read_text()
        marker="fn "+method+"("
        assert text.count(marker)==1
        start=text.index("{",text.index(marker))+1
        code='if std::env::var("P3_BYPASS").as_deref()==Ok("'+method+'"){return '+reply+';}'
        p.write_text(text[:start]+code+text[start:])
    args=[*rust(True),"-Ldependency=.","--extern","group_bridge=libgroup_bridge.rlib"]
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*args,"-Copt-level=0","-Cdebug-assertions=no","--crate-name=exact_game_physics_3d",
        "--crate-type=rlib",src/"lib.rs","-o","libquery_control.rlib")
    run(*args,"--test","--extern","exact_game_physics_3d=libquery_control.rlib",crate/"tests/queries.rs","-o","query-control")
    counts={}
    for name in ["control",*forced]:
        log=run("env","P3_BYPASS="+name,"./query-control","--include-ignored","--test-threads=1",reject=name!="control")
        failed=re.findall(r"^test (.+) \.\.\. FAILED$",log,re.M)
        passed=re.findall(r"^test (.+) \.\.\. ok$",log,re.M)
        assert passed and len(passed)+len(failed)==4 and bool(failed)==(name!="control"),(name,log[-1200:])
        counts[name]=dict(passed=len(passed),failed=failed)
        print(name,counts[name],flush=True)
    evidence["bypasses"]=counts
    from delivery_controls import controls
    evidence["delivery"]=controls()
    Path("geometry/query-controls.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    query_controls()
