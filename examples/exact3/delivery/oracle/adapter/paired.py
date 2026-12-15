"""Optimized, alternating whole-process samples of the signed fixture."""
import os,subprocess,tempfile,time
from pathlib import Path
from overlay import install
from integrate import build_journeys


def pairs(run,work,rust,modules):
    install(rust,work/"overlay")
    code=""
    for name in modules:
        code+=f'#[link(name="{name}",kind="static")] unsafe extern "C" {{}}\n'
        code+=f'pub mod {name} {{ include!("{work}/{name}.rs"); }}\n'
    src=work/"delivery_k.rs"
    src.write_text(code)
    run("rustc","--edition=2021","--crate-type=rlib","-Lnative="+str(work),
        "-Copt-level=3","-Cpanic=abort",src,"-o",work/"libdelivery_k.rlib",cwd=rust)
    build_journeys(run,work,rust,release=True)
    def sample(name):
        with tempfile.TemporaryDirectory(dir=work) as trial:
            rss=Path(trial)/"usage"
            cmd=["/usr/bin/time","-o",str(rss),"-f","%M",str(work/name),"full"]
            start=time.monotonic_ns()
            p=subprocess.run(cmd,cwd=trial,env=dict(os.environ,TMPDIR=trial),capture_output=True,check=True)
            elapsed=time.monotonic_ns()-start
            assert p.stdout.strip()==b"Ok(())",p
            return elapsed,int(rss.read_text())
    for name in ("hybrid","reference"): sample(name)
    print("signed_stage_launch_rollback_prune")
    print("pair,rust_ns,hybrid_ns,rust_peak_kib,hybrid_peak_kib")
    for i in range(9):
        order=["reference","hybrid"]
        if i%2: order.reverse()
        points={name:sample(name) for name in order}
        (a,b),(c,d)=points["reference"],points["hybrid"]
        print(f"{i},{a},{c},{b},{d}")
