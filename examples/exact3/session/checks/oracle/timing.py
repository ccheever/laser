import os
import re
import shutil
import statistics
import sys
from pathlib import Path


def baseline(run,cargo,tree,target,dest,lib="session",workload="eight failure replies with owned messages"):
    os.environ.update(SES_BINDINGS=str(dest/f"{lib}.rs"), CARGO_PROFILE_RELEASE_LTO="off")
    from adapter.install import overlays
    folder=tree/"ses_bench"
    folder.mkdir()
    (folder/"Cargo.toml").write_text("""[package]
name = "ses_bench"
version = "0.1.0"
edition.workspace = true

[[bin]]
name = "ses_bench"
path = "main.rs"

[dependencies]
contract-syntax = { path = "../contract/syntax" }
exact-engine-api = { path = "../engine/api" }
serde_json = "1"
""")
    workspace=tree/"Cargo.toml"
    workspace.write_text(workspace.read_text().replace('members = [','members = [\n    "ses_bench",',1))
    with (tree/"Cargo.lock").open("a") as lock:
        lock.write("""
[[package]]
name = "ses_bench"
version = "0.1.0"
dependencies = ["contract-syntax", "exact-engine-api", "serde_json"]
""")
    shutil.copyfile("oracle/bench.rs",folder/"main.rs")
    for name,source in overlays(tree).items():
        (folder/name).write_text(source.replace("use ses_bindings as k;", "use crate::ses_bindings as k;"))
    cargo("rustc","--release","-p","ses_bench","--",f"-Lnative={dest}",f"-lstatic={lib}")
    exe=target/"release/ses_bench"
    result=measure(run,exe,"reply",workload)
    result["integrated_request"]=measure(run,exe,"request","parse and match reordered nested JSON")
    result["integrated_delivery"]=measure(run,exe,"delivery","refuse then accept a counted fetch and take outputs")
    return result


def measure(run,exe,mode,workload):
    result={"workload":workload,"load":os.getloadavg()}
    for side in ["rust","k"]:
        p=run(shutil.which("time"),"-l" if sys.platform=="darwin" else "-v",exe,side,mode)
        if sys.platform=="darwin":
            rss=int(re.search(r"(\d+)\s+maximum resident",p.stderr)[1])
        else:
            rss=int(re.search(r"Maximum resident set size .*?:\s*(\d+)",p.stderr)[1])*1024
        result[side+"_max_rss_bytes"]=rss
    raw=run(exe,"paired",mode).stdout.strip()
    print(workload,"rust_ns,k_ns,control_rust_ns,bytes_or_matches")
    print(raw)
    rows=[list(map(int,l.split(","))) for l in raw.splitlines()]
    result["columns"]=["rust_ns","k_ns","control_rust_ns","bytes" if mode=="reply" else "matches"]
    assert len(rows)==11 and len({row[3] for row in rows})==1
    result["samples"]=rows
    result["median_ns"]=[statistics.median(c) for c in list(zip(*rows))[:3]]
    result["paired_percent_quartiles"]=statistics.quantiles(
        [(k/r-1)*100 for r,k,_,_ in rows],n=4,method="inclusive")
    return result
