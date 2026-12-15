import json, os, re, statistics, sys
from pathlib import Path

def benchmark(run,root,rust,work,abi,flags,evidence):
    exe=work/"carry"
    run("rustc",root/"oracle/bench.rs",*flags,"-Lnative="+str(abi),"-lstatic=tracks",
        "-o",exe,cwd=rust,env=dict(os.environ,GD_BINDINGS=str(abi/"tracks.rs")))
    carry=list(map(int,run(exe,"verify").split()))
    samples=[]
    print("fr_carry_64 8192 rows per sample, 64 calls per row",flush=True)
    for i in range(11):
        order=["rust","k","control"]
        if i%2: order.reverse()
        if i%2: order[0],order[1]=order[1],order[0]
        row={"order":order}
        for name in order:
            mode="k" if name=="k" else "rust"
            if sys.platform=="darwin":
                # BSD time reports a child's peak in bytes. /proc is Linux-only.
                output=run("time","-l",exe,mode)
                ns,checksum,_=map(int,output.splitlines()[0].split())
                rss=int(re.search(r"(\d+)\s+maximum resident set size",output)[1])//1024
            else:
                ns,checksum,rss=map(int,run(exe,mode).split())
            assert rss>0
            assert row.setdefault("checksum",checksum)==checksum
            row[name+"_ns"]=ns
            row[name+"_peak_kib"]=rss
        print(row,flush=True)
        samples.append(row)
    summary={}
    for name in ("k","control"):
        ratios=sorted(100*(s[name+"_ns"]/s["rust_ns"]-1) for s in samples)
        summary[name+"_percent"]=[round(ratios[j],2) for j in (2,5,8)]
    for name in ("rust","k"):
        summary[name+"_median_ns"]=statistics.median(s[name+"_ns"] for s in samples)
        summary[name+"_median_peak_kib"]=statistics.median(s[name+"_peak_kib"] for s in samples)
    print(summary,flush=True)
    print("Results in oracle/benchmark.json",flush=True)
    Path("oracle/benchmark.json").write_text(json.dumps(dict(host=evidence["host"],workload="fr_carry_64",
        compiler=evidence["compiler"],rust=evidence["rust"],rustc=evidence["rustc"],
        calls=524288,preflight=8256,carry_bytes=carry,summary=summary,samples=samples),indent=2)+"\n")
