from pathlib import Path
import os
import platform
import shutil
import statistics


def benchmark(run,tree,build):
    src=(tree/"session/src/lib.rs").read_text()
    start=src.index("pub(crate) fn digest(")
    (build/"digest.rs").write_text(src[start:src.index("\n}",start)+2])
    shutil.copy("oracle/bench.rs",build)
    run("rustc","--edition=2021","-O","bench.rs","-L.","-lstatic=hosting","-o","bench")
    pid=os.fork()
    if pid==0:
        os.chdir(build)
        with open("times.txt","w") as f:
            os.dup2(f.fileno(),1)
        os.execl("./bench","bench")
    _,status,usage=os.wait4(pid,0)
    assert status==0
    rows=[list(map(int,line.split())) for line in (build/"times.txt").read_text().splitlines()]
    assert len(rows)==12 and len({r[0] for r in rows})==1
    return dict(workload="100000 rotating journal digests", columns=["digest","rust_ns","k_ns","rust_control_ns"],
                samples=rows,median_ns=list(map(statistics.median,zip(*(row[1:] for row in rows)))),
                combined_peak_bytes=usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024))
