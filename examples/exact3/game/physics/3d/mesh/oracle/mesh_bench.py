"""Time the same owned sealing workload, count peak live bytes separately."""
import json
import shutil
from pathlib import Path
from check import build, rust, run, evidence
from check_mesh import native, library


def bench():
    (build/"mesh.lsrk").write_text(library(groups=("mesh",)))
    native()
    shutil.copyfile("mesh/oracle/bench.rs",build/"bench.rs")
    evidence["workload"]="Seal each table and enumerate triangle clusters"
    print(evidence["workload"],flush=True)
    for metric,flags in (("ns",[]),("peak_live_bytes",["--cfg","heap"])):
        run(*rust(),"--extern","mesh_bridge=libmesh_bridge.rlib",*flags,"bench.rs","-o","bench")
        rows=[]
        for line in run("./bench").splitlines():
            pair,engine,count,rounds,value=line.split()
            rows.append(dict(pair=int(pair),engine=engine,tables=int(count),rounds=int(rounds),value=int(value)))
            print(metric,line,flush=True)
        evidence[metric]=rows
    Path("mesh/bench.json").write_text(json.dumps(evidence,indent=2)+"\n")
