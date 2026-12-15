import os
import subprocess
import sys
from pathlib import Path
from adapter.integrate import overlay,binding,OUT
from run import RUST, run
from host import rust

def sample(path):
    if sys.platform=="linux":
        return tuple(map(int,run(path,capture=True).split()))
    with subprocess.Popen([path],stdout=subprocess.PIPE,text=True) as job:
        _,status,usage=os.wait4(job.pid,0)
        job.returncode=os.waitstatus_to_exitcode(status)
        assert job.returncode==0
        checksum,ns=map(int,job.stdout.read().split())
    # Darwin reports bytes.
    peak=usage.ru_maxrss
    return checksum,ns,peak//1024 if sys.platform=="darwin" else peak

def benchmark():
    work=overlay()
    flags=binding()
    src=Path(__file__).with_suffix(".rs")
    for name,args in [("rust",rust()),("adapted",rust(work,"--target-dir",OUT/"cargo",env={**os.environ,"RUSTFLAGS":flags}))]:
        run("rustc",*args,f"-Ldependency={OUT}",src,"-o",OUT/name,cwd=RUST)
        scale=OUT/f"{name}_scale"
        run("rustc",*args,f"-Ldependency={OUT}",src.with_name("scale.rs"),"-o",scale,cwd=RUST)
        print(name,"scale,items,median_ns")
        run(scale)
        # Exercise the actual optimized ABI before timing just the workload.
        for program,expected in [("trace","vectors"),("cases","cases"),("extra","extra")]:
            binary=OUT/f"{name}-{program}"
            run("rustc",*args,f"-Ldependency={OUT}",src.with_name(program+".rs"),"-o",binary,cwd=RUST)
            assert run(binary,capture=True)==src.with_name(expected+".txt").read_text()
    print("default fragments, 8 x 8192, drain 256")
    print("pair,first,rust_ns,adapter_ns,rust_peak_kib,adapter_peak_kib,checksum")
    for i in range(8):
        order=["rust","adapted"][::1 if i%2==0 else -1]
        r={name:sample(OUT/name) for name in order}
        c,t,m=r["rust"]
        other,u,n=r["adapted"]
        assert c==other
        print(f"{i},{order[0]},{t},{u},{m},{n},{c}")
