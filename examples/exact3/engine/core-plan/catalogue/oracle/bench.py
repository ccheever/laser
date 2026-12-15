import os, shutil, subprocess
from pathlib import Path
from statistics import median

def benchmark(work,tree,run,args):
    shutil.copy(tree/"engine/core-plan/src/vocab.rs",work)
    shutil.copy("oracle/bench.rs",work)
    run(None,"rustc","--edition=2021","-Copt-level=3",*args,"bench.rs","-L","abi","-lstatic=catalogue","-o","bench")
    with (work/"bench.tsv").open("w") as out:
        p=subprocess.Popen(["./bench"],stdout=out,cwd=work)
        _,status,usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        if p.returncode: raise RuntimeError("benchmark count mismatch")
    raw=(work/"bench.tsv").read_text()
    print(raw,end="")
    rows=[list(map(int,r.split("\t"))) for r in raw.splitlines()[1:]]
    print("Medians in ns",*(median(r[i] for r in rows) for i in [1,2,3]))
    print("Process peak RSS (KiB on Linux)",usage.ru_maxrss)
    print("Shared input bytes",32768*8,"K archive bytes",(work/"abi/libcatalogue.a").stat().st_size)
