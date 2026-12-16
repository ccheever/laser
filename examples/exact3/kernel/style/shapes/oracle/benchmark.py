"""Measure the whole Rust consumer including ABI buffers and destruction."""
import re, shutil, subprocess, sys
from statistics import median
import integration


def measure(g,env):
    c=g.c
    bins={}
    for folder in ("stock","integrated"):
        if folder=="integrated":
            integration.overlay.apply(g.prepare(folder))
        shutil.copy(g.here/"bench.rs",g.work/folder/"kernel/style/examples/shapes_bench.rs")
        c.cargo(folder,"build","-p","exact-kernel-style","--example","shapes_bench",
                env=env if folder=="integrated" else None)
        bins[folder]=c.target/folder/"release/examples/shapes_bench"
    expected=c.run(bins["stock"])
    assert expected and c.run(bins["integrated"])==expected
    samples=[]
    first=None
    for i in range(9):
        order=["stock","integrated","control"]
        order=order[i%3:]+order[:i%3]
        if i%2:
            order.reverse()
        sample={}
        for name in order:
            exe=bins.get(name,bins["stock"])
            mac=sys.platform=="darwin"
            options=["-l"] if mac else ["-f","%M maximum resident set size"]
            p=subprocess.run([shutil.which("time"),*options,exe,"timed"],
                             capture_output=True,text=True,check=True)
            assert p.stdout.startswith(expected)
            ns,total,warmup,calls=map(int,p.stdout[len(expected):].split())
            if first is None:
                first=total
            assert total==first and total>0
            rss=int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1])
            sample[name]=dict(ns=ns,peak_rss_bytes=rss if mac else 1024*rss)
        samples.append(sample)
        print(sample,flush=True)
    c.report.update(workload="ordered corners, shapes and clips, parse, write CSS and drop",
                    outputs=expected.splitlines(),calls=calls,warmup=warmup,checksum=first,samples=samples,
                    paired_change_pct=median(100*(s["integrated"]["ns"]/s["stock"]["ns"]-1) for s in samples))
