"""Exercise packet and binary64 transforms against the original private methods."""
import json,shutil,sys
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,crate,run,rust

def compare(cases=1_000_000):
    work=build/"query-floats"
    if work.exists(): shutil.rmtree(work)
    src=work/"3d/src"
    shutil.copytree(crate/"src",src)
    for name in ("core","sources","hulls"):
        (work/name).symlink_to(crate.parent/name,target_is_directory=True)
    shutil.copyfile(Path(__file__).with_name("retained")/"frames.rs",src/"geometry/frame_cases.rs")
    with (src/"geometry/query_shapes.rs").open("a") as f:
        f.write('\n#[path="frame_cases.rs"] pub(crate) mod frame_cases;\n')
    with (src/"lib.rs").open("a") as f:
        f.write(f"\nfn main() {{ geometry::query_shapes::frame_cases::compare({cases}) }}\n")
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*rust(True),"-Ldependency=.",
        "--extern","group_bridge=libgroup_bridge.rlib",src/"lib.rs","-o","query-runs")
    rows,success,bounds,nan_bits=json.loads(run("./query-runs"))
    assert rows==cases==success+bounds and min(success,bounds)>0
    print("query frames",rows,success,bounds,nan_bits,flush=True)
    return dict(frames=rows,delivered=success,bounds=bounds,nan_bit_differences=nan_bits)
