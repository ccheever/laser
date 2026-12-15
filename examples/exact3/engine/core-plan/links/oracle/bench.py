import json
import os
from pathlib import Path
import platform
import resource
import statistics
import subprocess


def measure(run, rust, work, pins):
    build=run(0,"cargo","build","--offline","--locked","--release","--config","profile.release.lto=false",
              "-p","exact-core-plan","--message-format=json",cwd=rust)
    libs=[Path(f) for line in build.splitlines() for f in json.loads(line).get("filenames",[])
          if f.endswith((".rlib",".dylib",".so"))]
    core,=[f for f in libs if f.name.startswith("libexact_core_plan")]
    os.environ["CP_ABI"]=str(work/"abi")
    run(0,"rustc","--edition=2024","-Copt-level=3","-Cpanic=abort","--extern",f"exact_core_plan={core}",
        *sorted({f"-Ldependency={f.parent}" for f in libs}),"-L","abi","-lstatic=links",
        Path("oracle/bench.rs").resolve(),"-o","bench")
    def sample(arm):
        with (work/"sample").open("w") as output:
            child=subprocess.Popen(["./bench",arm],cwd=work,stdout=output)
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
            if child.returncode: raise RuntimeError(f"{arm} benchmark failed")
        ns,total=map(int,(work/"sample").read_text().split())
        kib=usage.ru_maxrss//1024 if platform.system()=="Darwin" else usage.ru_maxrss
        return dict(ns=ns,checksum=total,peak_kib=kib)
    pairs=[]
    for i in range(10):
        arms=["rust","k"] if i%2==0 else ["k","rust"]
        pair={arm:sample(arm) for arm in arms}
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        if i:
            print(i,pair,flush=True)
            pairs.append(pair)
    ratios=[p["k"]["ns"]/p["rust"]["ns"] for p in pairs]
    report=dict(pins,workload="carried_kind",queries=4096*512,pairs=pairs,
                median_ratio=statistics.median(ratios),quartiles=statistics.quantiles(ratios))
    Path("baseline.json").write_text(json.dumps(report,indent=2)+"\n")
