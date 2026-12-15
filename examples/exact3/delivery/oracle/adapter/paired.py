"""Optimized, alternating whole-process samples of the signed fixture."""
import os,subprocess,sys,tempfile,time
from pathlib import Path
from overlay import install
from integrate import build_journeys


def measure(cmd,cwd):
    # wait4 reports bytes on Darwin and KiB on Linux. Capture output
    # in a file so the child cannot block on a full pipe before wait.
    with tempfile.TemporaryFile(dir=cwd) as output:
        start=time.monotonic_ns()
        with subprocess.Popen(cmd,cwd=cwd,env=dict(os.environ,TMPDIR=str(cwd)),stdout=output) as child:
            _,status,usage=os.wait4(child.pid,0)
            elapsed=time.monotonic_ns()-start
            child.returncode=os.waitstatus_to_exitcode(status)
            if child.returncode:
                raise subprocess.CalledProcessError(child.returncode,cmd)
        output.seek(0)
        return elapsed,usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1),output.read()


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
            elapsed,rss,output=measure([work/name,"full"],trial)
            assert output.strip()==b"Ok(())",output
            return elapsed,rss
    for name in ("hybrid","reference"): sample(name)
    print("signed_stage_launch_rollback_prune")
    print("pair,rust_ns,hybrid_ns,rust_peak_kib,hybrid_peak_kib")
    for i in range(9):
        order=["reference","hybrid"]
        if i%2: order.reverse()
        points={name:sample(name) for name in order}
        (a,b),(c,d)=points["reference"],points["hybrid"]
        print(f"{i},{a},{c},{b},{d}")
