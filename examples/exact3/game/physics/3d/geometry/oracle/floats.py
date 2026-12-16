"""Link private stock methods and the same native K binding in one process."""
import shutil,sys,json
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,crate,run,rust

def compare():
    work=build/"float-cases"
    if work.exists(): shutil.rmtree(work)
    src=work/"3d/src"
    shutil.copytree(crate/"src",src)
    for name in ("core","sources","hulls"):
        (work/name).symlink_to(crate.parent/name,target_is_directory=True)
    with (src/"geometry/mod.rs").open("a") as f:
        f.write("\n"+Path("geometry/oracle/retained/floats.rs").read_text())
    with (src/"lib.rs").open("a") as f:
        f.write("\nfn main() { geometry::compare_specials() }\n")
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*rust(True),"-Ldependency=.",
        "--extern","group_bridge=libgroup_bridge.rlib",src/"lib.rs","-o","float-runs")
    totals=json.loads(run("./float-runs"))
    assert len(totals)==4 and min(totals)>0
    result=dict(zip(("mass","input","slop","f64_finite"),totals))
    print("bits",result,flush=True)
    return result

if __name__=="__main__": compare()
