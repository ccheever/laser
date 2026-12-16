"""Compare optimized stock mass.rs and the generated K ABI in one process."""
import sys,shutil,json,subprocess
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,crate,evidence,run,rust,laser,root
from native import native

def bench():
    work=build/"bench"
    if work.exists(): shutil.rmtree(work)
    src=work/"3d/src"
    shutil.copytree(crate/"src",src)
    for name in ("core","sources","hulls"):
        (work/name).symlink_to(crate.parent/name,target_is_directory=True)
    with (src/"geometry/mod.rs").open("a") as f:
        f.write("\n"+Path("geometry/oracle/bench.rs").read_text())
    with (src/"lib.rs").open("a") as f:
        f.write("\nfn main() { geometry::time_masses() }\n")
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*rust(True),"-Ldependency=.",
        "--extern","group_bridge=libgroup_bridge.rlib",src/"lib.rs","-o","mass-bench")
    # A fresh parent, so the compiler cannot contribute to RUSAGE_CHILDREN.
    raw=run("python3","-c","import resource,subprocess; subprocess.run(['./mass-bench'],check=True); print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)")
    print(raw,flush=True)
    sizes,*rows,rss=raw.splitlines()
    samples=[list(map(int,line.split())) for line in rows]
    assert len(samples)==11 and all(len(row)==5 for row in samples)
    evidence.update(workload="mixed primitive mass",version=run(laser,"--version").strip(),
        bytes=dict(zip(["rust_input","k_input","rust_optional_output","k_optional_output"],map(int,sizes.split()[1:]))),
        process_maxrss_bytes=int(rss)*(1 if sys.platform=="darwin" else 1024),
        columns=["calls","rust_ns","k_ns","rust_control_ns","digest"],samples=samples)
    (root/"geometry/bench.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    native()
    bench()
