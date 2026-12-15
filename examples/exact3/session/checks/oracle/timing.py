import os
import re
import shutil
import statistics
import sys
from pathlib import Path


def baseline(run,cargo,tree,target,dest,lib="session",workload="eight failure replies with owned messages"):
    os.environ.update(SES_BINDINGS=str(dest/f"{lib}.rs"), CARGO_PROFILE_RELEASE_LTO="off")
    examples=tree/"session/examples"
    shutil.copyfile("oracle/bench.rs",examples/"ses_bench.rs")
    cargo("rustc","--release","-p","exact-session","--example","ses_bench","--",
          f"-Lnative={dest}",f"-lstatic={lib}")
    exe=target/"release/examples/ses_bench"
    result={"workload":workload,"load":os.getloadavg()}
    for side in ["rust","k"]:
        p=run(shutil.which("time"),"-l" if sys.platform=="darwin" else "-v",exe,side)
        if sys.platform=="darwin":
            rss=int(re.search(r"(\d+)\s+maximum resident",p.stderr)[1])
        else:
            rss=int(re.search(r"Maximum resident set size .*?:\s*(\d+)",p.stderr)[1])*1024
        result[side+"_max_rss_bytes"]=rss
    raw=run(exe,"paired").stdout.strip()
    print("rust_ns,k_ns,control_rust_ns,bytes")
    print(raw)
    rows=[list(map(int,l.split(","))) for l in raw.splitlines()]
    result["columns"]=["rust_ns","k_ns","control_rust_ns","bytes"]
    result["samples"]=rows
    result["median_ns"]=[statistics.median(c) for c in list(zip(*rows))[:3]]
    result["paired_percent_quartiles"]=statistics.quantiles(
        [(k/r-1)*100 for r,k,_,_ in rows],n=4,method="inclusive")
    return result
